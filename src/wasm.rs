//! Single-flight worker protocol. JS writes a UTF-8 JSON request into the buffer.
//! Rendering replaces it with either a PNG or a UTF-8 error message.
use crate::RenderOptions;
use anyhow::Result;
use serde::Deserialize;
use std::cell::RefCell;

thread_local! {
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[derive(Deserialize)]
struct Request {
    svg: String,
    theme: String,
    scale: f32,
    padding: f32,
    background: Option<String>,
}

fn render(bytes: &[u8]) -> Result<Vec<u8>> {
    let req: Request = serde_json::from_slice(bytes)?;
    let opts = RenderOptions {
        scale: req.scale,
        padding: req.padding,
        background: req.background,
        ..Default::default()
    };
    opts.validate()?;
    opts.rasterize(&req.svg, &req.theme)
}

/// The returned pointer is valid only until the next buffer resize or render.
#[unsafe(no_mangle)]
pub extern "C" fn input_buffer(len: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|buf| {
        buf.resize(len, 0);
        buf.as_mut_ptr()
    })
}

/// Return the output length, negated for errors.
#[unsafe(no_mangle)]
pub extern "C" fn render_png() -> i32 {
    BUFFER.with_borrow_mut(|buf| match render(buf) {
        Ok(png) => {
            *buf = png;
            buf.len() as i32
        }
        Err(err) => {
            *buf = format!("{err:#}").into_bytes();
            -(buf.len() as i32)
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn output_buffer() -> *const u8 {
    BUFFER.with_borrow(|buf| buf.as_ptr())
}
