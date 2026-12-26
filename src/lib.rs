//! A reusable, offline Mermaid renderer. Create one renderer per worker thread.
//!
//! ```
//! use mermaidrender::{Renderer, RenderOptions};
//! let renderer = Renderer::new()?;
//! let png = renderer.render_png("flowchart LR; A-->B", &RenderOptions::default())?;
//! assert!(png.starts_with(b"\x89PNG"));
//! # Ok::<(), anyhow::Error>(())
//! ```
#[cfg(not(target_arch = "wasm32"))]
mod engine;
mod raster;
#[cfg(target_arch = "wasm32")]
mod wasm;

use anyhow::{Context, Result, ensure};
use resvg::tiny_skia::Color;

/// Maximum input size in bytes. Mermaid also applies its own character and layout limits.
pub const MAX_SOURCE_BYTES: usize = 200_000;

/// Options shared by one-shot and persistent rendering.
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Number of physical pixels per Mermaid layout pixel.
    pub scale: f32,
    /// Extra space on each side in layout pixels.
    pub padding: f32,
    /// A built-in Mermaid theme. Diagram-level configuration takes precedence.
    pub theme: String,
    /// CSS color or `transparent`. None picks a background for the resolved theme.
    pub background: Option<String>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            scale: 2.0,
            padding: 8.0,
            theme: "default".into(),
            background: None,
        }
    }
}

impl RenderOptions {
    fn validate(&self) -> Result<()> {
        ensure!(
            (0.1..=16.0).contains(&self.scale),
            "scale must be between 0.1 and 16"
        );
        ensure!(
            (0.0..=4096.0).contains(&self.padding),
            "padding must be between 0 and 4096"
        );
        ensure!(
            matches!(
                self.theme.as_str(),
                "default"
                    | "dark"
                    | "forest"
                    | "neutral"
                    | "base"
                    | "classic"
                    | "classic-dark"
                    | "neo"
                    | "neo-dark"
                    | "redux"
                    | "redux-dark"
                    | "redux-color"
                    | "redux-dark-color"
            ),
            "unknown Mermaid theme: {}",
            self.theme
        );
        Ok(())
    }

    fn rasterize(&self, svg: &str, theme: &str) -> Result<Vec<u8>> {
        raster::png(svg, self.scale, self.padding, self.color(theme)?)
    }

    fn color(&self, theme: &str) -> Result<Color> {
        let default = match theme {
            "dark" => "#13141f",
            "classic-dark" | "neo-dark" | "redux-dark" | "redux-dark-color" => "#333333",
            _ => "#ffffff",
        };
        let css = self.background.as_deref().unwrap_or(default);
        let c = css
            .parse::<svgtypes::Color>()
            .with_context(|| format!("invalid background color: {css}"))?;
        Ok(Color::from_rgba8(c.red, c.green, c.blue, c.alpha))
    }
}

/// An instance of QuickJS with the complete standard Mermaid bundle already loaded.
#[cfg(not(target_arch = "wasm32"))]
pub struct Renderer(engine::Engine);

#[cfg(not(target_arch = "wasm32"))]
impl Renderer {
    pub fn new() -> Result<Self> {
        Ok(Self(engine::Engine::new().context("initializing Mermaid")?))
    }

    /// Render UTF-8 diagram text to a complete PNG file in memory.
    pub fn render_png(&self, source: &str, options: &RenderOptions) -> Result<Vec<u8>> {
        ensure!(
            source.len() <= MAX_SOURCE_BYTES,
            "diagram exceeds {MAX_SOURCE_BYTES} bytes"
        );
        ensure!(!source.trim().is_empty(), "empty Mermaid diagram");
        options.validate()?;
        let (svg, theme) = self.0.layout(source, &options.theme)?;
        options.rasterize(&svg, &theme)
    }
}
