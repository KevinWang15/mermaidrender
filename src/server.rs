use crate::Job;
use anyhow::{Context, Result, anyhow, ensure};
use clap::Args;
use mermaidrender::Renderer;
use serde_json::json;
use std::{
    io::{Cursor, Read},
    sync::Arc,
    thread,
    time::Instant,
};
use tiny_http::{Header, Method, Request, Response, Server};

#[derive(Args)]
pub struct ServerArgs {
    /// Bind address
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// TCP port
    #[arg(short, long, default_value_t = 3000)]
    port: u16,

    /// Number of persistent renderers
    #[arg(short, long, default_value_t = 2, value_parser = clap::value_parser!(u8).range(1..=32))]
    workers: u8,
}

type Reply = Response<Cursor<Vec<u8>>>;
const MAX_BODY: usize = 512 * 1024;

fn json_reply(status: u16, value: serde_json::Value) -> Reply {
    Response::from_data(value.to_string())
        .with_status_code(status)
        .with_header(Header::from_bytes("Content-Type", "application/json").unwrap())
}

fn parse_job(request: &mut Request, query: &str) -> Result<Job> {
    if request.method() == &Method::Get {
        return Ok(serde_urlencoded::from_str(query)?);
    }
    let json = request.headers().iter().any(|header| {
        header.field.equiv("Content-Type")
            && header
                .value
                .as_str()
                .split(';')
                .next()
                .unwrap_or_default()
                .trim()
                .eq_ignore_ascii_case("application/json")
    });
    let mut body = String::new();
    request
        .as_reader()
        .take(MAX_BODY as u64 + 1)
        .read_to_string(&mut body)?;
    ensure!(
        body.len() <= MAX_BODY,
        "request body exceeds {MAX_BODY} bytes"
    );
    if json {
        ensure!(query.is_empty(), "include options in the JSON body");
        Ok(serde_json::from_str(&body).context("invalid JSON request")?)
    } else {
        let mut job: Job = serde_urlencoded::from_str(query)?;
        ensure!(
            job.mermaid.is_none(),
            "provide Mermaid text only in the POST body"
        );
        job.mermaid = Some(body);
        Ok(job)
    }
}

fn handle(request: &mut Request, renderer: &Renderer, workers: u8) -> Reply {
    let url = request.url().to_owned();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    match (request.method(), path) {
        (Method::Get, "/health") => json_reply(200, json!({"status": "ok", "workers": workers})),
        (Method::Get | Method::Post, "/render") => {
            if query.len() > MAX_BODY || request.body_length().is_some_and(|n| n > MAX_BODY) {
                return json_reply(413, json!({"error": "request too large"}));
            }
            let start = Instant::now();
            match parse_job(request, query).and_then(|job| job.render(renderer)) {
                Ok(bytes) => Response::from_data(bytes)
                    .with_header(Header::from_bytes("Content-Type", "image/png").unwrap())
                    .with_header(
                        Header::from_bytes(
                            "X-Render-Time-Ms",
                            format!("{:.2}", start.elapsed().as_secs_f64() * 1000.0),
                        )
                        .unwrap(),
                    ),
                Err(err) => json_reply(400, json!({"error": format!("{err:#}")})),
            }
        }
        (_, "/render" | "/health") => json_reply(405, json!({"error": "method not allowed"})),
        _ => json_reply(404, json!({"error": "use /render or /health"})),
    }
}

pub fn run(args: ServerArgs) -> Result<()> {
    let server = Arc::new(
        Server::http((args.host.as_str(), args.port))
            .map_err(|e| anyhow!("unable to bind server: {e}"))?,
    );
    let mut handles = Vec::new();
    for id in 0..args.workers {
        let server = Arc::clone(&server);
        let worker = thread::Builder::new()
            .name(format!("renderer-{id}"))
            .stack_size(8 * 1024 * 1024);
        handles.push(worker.spawn(move || -> Result<()> {
            let renderer = Renderer::new()?;
            for mut request in server.incoming_requests() {
                let response = handle(&mut request, &renderer, args.workers);
                // A disconnected client should not stop a worker.
                let _ = request.respond(response);
            }
            Ok(())
        })?);
    }
    eprintln!(
        "Listening on http://{} with {} workers",
        server.server_addr(),
        args.workers
    );
    for handle in handles {
        handle
            .join()
            .map_err(|_| anyhow!("renderer thread panicked"))??;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiny_http::TestRequest;

    #[test]
    fn get_text_and_json_produce_the_same_png() {
        let renderer = Renderer::new().unwrap();
        let get = TestRequest::new()
            .with_path("/render?mermaid=graph%20LR%3B%20A--%3EB&scale=1&transparent=true");
        let text = TestRequest::new()
            .with_method(Method::Post)
            .with_path("/render?scale=1&transparent=true")
            .with_body("graph LR; A-->B");
        let json = TestRequest::new()
            .with_method(Method::Post)
            .with_path("/render")
            .with_header(
                Header::from_bytes("Content-Type", "application/json; charset=utf-8").unwrap(),
            )
            .with_body(r#"{"mermaid":"graph LR; A-->B","scale":1,"transparent":true}"#);
        let render = |req: TestRequest| {
            let reply = handle(&mut req.into(), &renderer, 1);
            assert_eq!(reply.status_code().0, 200);
            assert!(
                reply
                    .headers()
                    .iter()
                    .any(|h| h.field.equiv("Content-Type") && h.value == "image/png")
            );
            let bytes = reply.into_reader().into_inner();
            assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
            bytes
        };
        let expected = render(get);
        assert_eq!(expected, render(text));
        assert_eq!(expected, render(json));
    }

    #[test]
    fn bad_requests_return_json_and_health_stays_available() {
        let renderer = Renderer::new().unwrap();
        for (path, status) in [
            ("/render", 400),
            ("/render?mermaid=invalid", 400),
            ("/render?scale=bad", 400),
            ("/nope", 404),
            ("/health", 200),
        ] {
            let mut request = TestRequest::new().with_path(path).into();
            let reply = handle(&mut request, &renderer, 1);
            assert_eq!(reply.status_code().0, status);
            let value: serde_json::Value = serde_json::from_reader(reply.into_reader()).unwrap();
            if status == 200 {
                assert_eq!(value["status"], "ok");
            } else {
                assert!(value["error"].is_string());
            }
        }
    }
}
