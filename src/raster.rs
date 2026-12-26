use anyhow::{Context, Result, ensure};
use resvg::{
    tiny_skia::{Color, Pixmap, Transform},
    usvg::{self, fontdb},
};
use std::sync::{Arc, LazyLock};

// Mermaid's default layout uses Arimo-compatible metrics. Supply matching
// outlines and a CJK fallback without scanning the host's font directories.
static FONTS: LazyLock<usvg::FontdbResolver> = LazyLock::new(|| {
    usvg::FontdbResolver::new(|| {
        let mut db = fontdb::Database::new();
        let fonts: &[&[u8]] = &[
            include_bytes!("../assets/fonts/LiberationSans-Regular.ttf"),
            include_bytes!("../assets/fonts/LiberationSans-Bold.ttf"),
            include_bytes!("../assets/fonts/LiberationSans-Italic.ttf"),
            include_bytes!("../assets/fonts/LiberationSans-BoldItalic.ttf"),
            include_bytes!("../assets/fonts/DroidSansFallbackFull.ttf"),
        ];
        for &bytes in fonts {
            db.load_font_source(fontdb::Source::Binary(Arc::new(bytes)));
        }
        db.set_sans_serif_family("Liberation Sans");
        db.set_serif_family("Liberation Sans");
        db
    })
});

pub fn png(svg: &str, scale: f32, padding: f32, background: Color) -> Result<Vec<u8>> {
    // usvg normally interprets image references as local paths. A diagram
    // must never cause the CLI or the HTTP worker to read an arbitrary file.
    let resolvers = usvg::Resolvers {
        font: &*FONTS,
        image_href: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _, _| None),
            resolve_data: Box::new(|_, _, _, _| None),
        },
    };
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers)
        .context("parsing Mermaid SVG")?;
    let size = tree.size();
    let extent = |n: f32| ((n + 2.0 * padding) * scale).ceil() as u32;
    let (width, height) = (extent(size.width()), extent(size.height()));
    ensure!(
        width <= 32_768 && height <= 32_768 && u64::from(width) * u64::from(height) <= 32_000_000,
        "image too large ({width}x{height}). Reduce the scale or diagram size"
    );
    let mut canvas = Pixmap::new(width, height).context("invalid image dimensions")?;
    canvas.fill(background);
    let transform = Transform::from_scale(scale, scale).pre_translate(padding, padding);
    resvg::render(&tree, transform, &mut canvas.as_mut());
    Ok(canvas.encode_png()?)
}
