mod server;

use anyhow::{Context, Result, ensure};
use clap::{Args, Parser, Subcommand};
use mermaidrender::{MAX_SOURCE_BYTES, RenderOptions, Renderer};
use serde::Deserialize;
use std::{
    fs,
    io::{self, IsTerminal, Read, Write},
    path::PathBuf,
};

#[derive(Parser)]
#[command(version, about, args_conflicts_with_subcommands = true)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,

    #[command(flatten)]
    job: Job,

    /// Read a UTF-8 Mermaid file (or - for stdin)
    #[arg(short, long, value_name = "FILE", conflicts_with = "mermaid")]
    input: Option<PathBuf>,

    /// Write PNG to this file (default: - for stdout)
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Serve /render and /health with persistent QuickJS workers
    Serve(server::ServerArgs),
}

/// The CLI, HTTP query string and JSON body accept the same diagram options.
#[derive(Args, Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    /// Mermaid source text (reads stdin if omitted)
    mermaid: Option<String>,

    /// Pixel density from 0.1 to 16 (default: 2)
    #[arg(short, long)]
    scale: Option<f32>,

    /// Extra padding on each side, before scaling (default: 8)
    #[arg(long)]
    padding: Option<f32>,

    /// Mermaid theme, e.g. default, dark, forest, neutral or classic
    #[arg(long)]
    theme: Option<String>,

    /// Background color, e.g. '#f0f4ff' or transparent
    #[arg(long)]
    bg: Option<String>,

    /// Use a transparent background
    #[arg(short, long, conflicts_with = "bg")]
    #[serde(default)]
    transparent: bool,
}

impl Job {
    fn render(self, renderer: &Renderer) -> Result<Vec<u8>> {
        ensure!(
            !(self.transparent && self.bg.is_some()),
            "choose either bg or transparent"
        );
        let defaults = RenderOptions::default();
        let options = RenderOptions {
            scale: self.scale.unwrap_or(defaults.scale),
            padding: self.padding.unwrap_or(defaults.padding),
            theme: self.theme.unwrap_or(defaults.theme),
            background: if self.transparent {
                Some("transparent".into())
            } else {
                self.bg
            },
        };
        renderer.render_png(&self.mermaid.context("missing mermaid source")?, &options)
    }
}

fn read_source(reader: impl Read) -> Result<String> {
    let mut source = String::new();
    reader
        .take(MAX_SOURCE_BYTES as u64 + 1)
        .read_to_string(&mut source)?;
    Ok(source)
}

fn main() -> Result<()> {
    let mut cli = Cli::parse();
    if let Some(Command::Serve(args)) = cli.command {
        return server::run(args);
    }
    if cli.job.mermaid.is_none() {
        cli.job.mermaid = Some(match cli.input {
            Some(path) if path.as_os_str() != "-" => read_source(
                fs::File::open(&path).with_context(|| format!("opening {}", path.display()))?,
            )?,
            _ => {
                ensure!(
                    !io::stdin().is_terminal() || cli.input.is_some(),
                    "pass a Mermaid diagram, use -i FILE, or pipe text on stdin (see --help)"
                );
                read_source(io::stdin().lock())?
            }
        });
    }
    let bytes = cli.job.render(&Renderer::new()?)?;
    match cli.output {
        Some(path) if path.as_os_str() != "-" => {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, bytes).with_context(|| format!("writing {}", path.display()))?;
        }
        _ => io::stdout().lock().write_all(&bytes)?,
    }
    Ok(())
}
