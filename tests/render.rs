use mermaidrender::{MAX_SOURCE_BYTES, RenderOptions, Renderer};
use resvg::tiny_skia::Pixmap;

const FLOW: &str = "flowchart LR; A-->B";

fn draw(renderer: &Renderer, source: &str, options: &RenderOptions) -> Pixmap {
    let bytes = renderer
        .render_png(source, options)
        .unwrap_or_else(|e| panic!("{source}: {e:#}"));
    let image = Pixmap::decode_png(&bytes).unwrap();
    let corner = image.pixels()[0];
    assert!(
        image.pixels().iter().filter(|&&p| p != corner).count() > 50,
        "empty image: {source}"
    );
    image
}

#[test]
fn upstream_diagram_families() {
    let renderer = Renderer::new().unwrap();
    let options = RenderOptions {
        scale: 0.5,
        ..Default::default()
    };
    for source in [
        include_str!("../examples/pipeline.mmd"),
        include_str!("../examples/sequence.mmd"),
        "pie title Results\n  \"Passed\" : 42\n  \"Failed\" : 2",
        "classDiagram\n  Animal <|-- Cat\n  Cat : +meow()",
        "stateDiagram-v2\n  [*] --> Idle\n  Idle --> Processing",
        "erDiagram\n  USER ||--o{ ORDER : places",
        "mindmap\n  root((Ideas))\n    Tea\n    Coffee",
        "gantt\n  dateFormat YYYY-MM-DD\n  Build :2026-01-01, 3d",
        "gitGraph\n  commit\n  branch feature\n  commit",
        "journey\n  section Build\n    Render: 5: User",
        "timeline\n  2025 : Design\n  2026 : Ship",
    ] {
        draw(&renderer, source, &options);
    }
}

#[test]
fn scale_padding_and_transparency_affect_pixels() {
    let renderer = Renderer::new().unwrap();
    let mut options = RenderOptions {
        scale: 1.0,
        padding: 0.0,
        ..Default::default()
    };
    let base = draw(&renderer, FLOW, &options);
    assert_eq!(&base.data()[..4], &[255, 255, 255, 255]);
    options.scale = 2.0;
    options.padding = 10.0;
    options.background = Some("transparent".into());
    let large = draw(&renderer, FLOW, &options);
    assert_eq!(large.width(), 2 * (base.width() + 20));
    assert_eq!(large.height(), 2 * (base.height() + 20));
    assert_eq!(large.pixels()[0].alpha(), 0);
    assert!(large.pixels().iter().any(|p| p.alpha() == 255));
    options.background = Some("#456789".into());
    let custom = draw(&renderer, FLOW, &options);
    assert_eq!(&custom.data()[..4], &[0x45, 0x67, 0x89, 255]);
}

#[test]
fn cjk_labels_use_distinct_glyphs() {
    let renderer = Renderer::new().unwrap();
    let a = draw(&renderer, "graph LR; A[输入]", &Default::default());
    let b = draw(&renderer, "graph LR; A[输出]", &Default::default());
    assert_eq!(a.width(), b.width());
    assert_ne!(
        a.data(),
        b.data(),
        "labels became identical missing-glyph boxes"
    );
}

#[test]
fn worker_recovers_after_errors_and_does_not_leak_diagram_settings() {
    let renderer = Renderer::new().unwrap();
    let options = RenderOptions::default();
    let before = draw(&renderer, FLOW, &options);
    for invalid in [
        "",
        "not a diagram",
        "flowchart LR; A[",
        &"X".repeat(MAX_SOURCE_BYTES + 1),
    ] {
        assert!(renderer.render_png(invalid, &options).is_err());
    }
    let dark = draw(
        &renderer,
        "---\nconfig:\n  theme: dark\n---\nflowchart LR; A-->B",
        &options,
    );
    assert_eq!(&dark.data()[..4], &[19, 20, 31, 255]);
    let after = draw(&renderer, FLOW, &options);
    assert_eq!(before.data(), after.data());
}

#[test]
fn rejects_bad_settings_and_oversized_rasters() {
    let renderer = Renderer::new().unwrap();
    for options in [
        RenderOptions {
            scale: f32::NAN,
            ..Default::default()
        },
        RenderOptions {
            scale: 20.0,
            ..Default::default()
        },
        RenderOptions {
            padding: -1.0,
            ..Default::default()
        },
        RenderOptions {
            theme: "unknown".into(),
            ..Default::default()
        },
        RenderOptions {
            background: Some("wat".into()),
            ..Default::default()
        },
        RenderOptions {
            scale: 16.0,
            padding: 1000.0,
            ..Default::default()
        },
    ] {
        assert!(renderer.render_png(FLOW, &options).is_err());
    }
}
