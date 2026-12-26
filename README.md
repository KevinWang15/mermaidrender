# mermaidrender

**Render Mermaid diagrams to PNG with one offline executable.** The binary includes Mermaid and fonts, so it runs on a laptop or in CI without Node.js, a browser or a GPU.

**[Try the playground](https://kevinwang15.github.io/mermaidrender/)** · **[Download binaries](https://github.com/KevinWang15/mermaidrender/releases/latest)** · [CLI](#cli) · [HTTP service](#http-service) · [Rust API](#rust-api) · [Fidelity Inspector](#fidelity-inspector)

<a href="https://kevinwang15.github.io/mermaidrender/">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/screenshots/playground-mobile.png">
    <img src="docs/screenshots/playground.png" alt="The playground shows Mermaid source and a deployment flowchart. A build runs unit, API and UI tests before deployment.">
  </picture>
</a>

Open [deploy.mmd](examples/deploy.mmd) in the playground, select **3×** and check **Transparent**. Your diagram stays in your browser. Use the same settings in CI to generate a 1764 × 1029 PNG.

```sh
mermaidrender -i deploy.mmd --scale 3 \
  --transparent -o deploy.png
```

## Install

Download and extract the archive for your system. The executable can be moved anywhere on your PATH.

| Platform | Downloads |
| --- | --- |
| Linux (static musl) | [x86-64](https://github.com/KevinWang15/mermaidrender/releases/latest/download/mermaidrender-linux-x86_64-musl.tar.gz) · [ARM64](https://github.com/KevinWang15/mermaidrender/releases/latest/download/mermaidrender-linux-arm64-musl.tar.gz) |
| macOS | [Apple Silicon](https://github.com/KevinWang15/mermaidrender/releases/latest/download/mermaidrender-macos-arm64.tar.gz) · [Intel](https://github.com/KevinWang15/mermaidrender/releases/latest/download/mermaidrender-macos-x86_64.tar.gz) |
| Windows | [x86-64](https://github.com/KevinWang15/mermaidrender/releases/latest/download/mermaidrender-windows-x86_64.zip) |

[SHA-256 checksums](https://github.com/KevinWang15/mermaidrender/releases/latest/download/SHA256SUMS.txt) are provided with each release.

### Build from source

Building requires Rust 1.89 or later and a C compiler for QuickJS-NG. The Mermaid bundle and fonts are checked into the repository.

```sh
cargo install --locked --git https://github.com/KevinWang15/mermaidrender
```

To work from a checkout, run `cargo build --release --locked` and use `target/release/mermaidrender`. The [build workflow](https://github.com/KevinWang15/mermaidrender/actions/workflows/build.yml) also packages Linux, macOS and Windows executables. Linux builds use static musl linking.

## CLI

Render a [sequence diagram](examples/sequence.mmd) with English and Chinese labels on a dark background.

```sh
mermaidrender -i examples/sequence.mmd --theme dark -o sequence.png
```

[![A terminal shows the command and its dark PNG, with a client sending a render request to mermaidrender and receiving the result.](docs/screenshots/cli.png)](examples/sequence.png)

The screenshot uses `img2sixel` to preview the [PNG](examples/sequence.png) in the terminal. Only `mermaidrender` is needed to create it.

```sh
# Pass a diagram directly on the command line.
mermaidrender 'flowchart LR; A[Source] --> B[Build] --> C[Ship]' -o diagram.png

# Read a file and write a high-resolution PNG.
mermaidrender -i examples/pipeline.mmd --scale 3 -o pipeline.png

# Pipe UTF-8 text in and raw PNG bytes out.
printf 'graph TD\n  A --> B\n' | mermaidrender --transparent -o - > graph.png

# Set a specific canvas color and margin.
mermaidrender 'flowchart LR; A-->B' --bg '#f4f7fb' --padding 24 -o graph.png
```

Input defaults to stdin and output defaults to stdout. The renderer finishes the PNG in memory before opening the destination file. Invalid input exits with a nonzero status and a diagnostic on stderr.

| CLI option | HTTP field | Default | Meaning |
| --- | --- | --- | --- |
| positional text or `-i FILE` | `mermaid` | stdin on CLI | UTF-8 Mermaid source |
| `-s`, `--scale` | `scale` | 2 | Output pixels per layout pixel, 0.1–16 |
| `--padding` | `padding` | 8 | Extra layout pixels on each side, 0–4096 |
| `--theme` | `theme` | `default` | Mermaid theme, e.g. `dark`, `forest`, `neutral` or `classic` |
| `--bg` | `bg` | Theme-dependent | Canvas color, e.g. `#112233`, `white` or `transparent` |
| `-t`, `--transparent` | `transparent` | false | Transparent canvas. Mutually exclusive with `bg` |

Mermaid front matter can override the selected theme. Dark themes get a dark canvas automatically. Transparency leaves the diagram's own node fills and labels intact.

## HTTP service

For a batch of diagrams, start the server once. Each worker keeps its QuickJS instance alive so later requests skip engine startup.

```sh
mermaidrender serve --host 127.0.0.1 --port 3000 --workers 2
```

`GET /health` returns JSON with the status and configured worker count. `/render` returns `image/png` with an `X-Render-Time-Ms` header. Invalid diagrams return HTTP 400 and a JSON error.

```sh
# URL-encoded GET
curl -fsSG http://127.0.0.1:3000/render \
  --data-urlencode 'mermaid=flowchart LR; A-->B' -d scale=3 -o flow.png

# Raw POST with options in the query string
curl -fsS 'http://127.0.0.1:3000/render?theme=dark' \
  -H 'Content-Type: text/plain' --data-binary @examples/sequence.mmd -o dark.png

# JSON POST with all options in the body
curl -fsS http://127.0.0.1:3000/render -H 'Content-Type: application/json' \
  -d '{"mermaid":"sequenceDiagram\n  Alice->>Bob: Hello","transparent":true}' -o hello.png
```

The server listens on loopback by default and has no built-in authentication or TLS. Keep it on a trusted network or put it behind an authenticated proxy with request limits.

## How it works

[![Mermaid text passes validation and goes through QuickJS layout to produce a PNG. Invalid input yields a diagnostic.](examples/pipeline.png)](examples/pipeline.mmd)

This project follows [texrender](https://github.com/KevinWang15/texrender)'s approach of embedding the upstream JavaScript layout engine in Rust and rasterizing its output on the CPU.

1. Cargo compiles the official [Mermaid 13.0.0](https://mermaid.js.org/config/usage) bundle and the [small adapter](js/render.js) into QuickJS bytecode at build time.
2. QuickJS-NG runs Mermaid's parser and layout algorithms. Mermaid's DOM-free renderer emits SVG with static colors. Diagram text is passed as a string argument.
3. [resvg](https://github.com/linebender/resvg) resolves text using bundled Liberation Sans and Droid Sans Fallback fonts. tiny-skia renders the scene at the requested scale and encodes the PNG.

The renderer uses the standard Mermaid bundle. Optional plugins, external images, custom fonts and browser interactions are unavailable. Glyph coverage depends on the bundled fonts. Rendering can differ from older Mermaid releases and browser screenshots.

The source limit is 200,000 UTF-8 bytes. Mermaid's own layout and source limits also apply. Output is capped at 32,768 pixels per side and 32 million pixels total. Reduce `--scale` for large diagrams.

## Rust API

Reuse a renderer for multiple diagrams on the same thread.

```rust
use mermaidrender::{RenderOptions, Renderer};

fn main() -> anyhow::Result<()> {
    let renderer = Renderer::new()?;
    let png = renderer.render_png("graph LR; A-->B", &RenderOptions::default())?;
    std::fs::write("diagram.png", png)?;
    Ok(())
}
```

## WebAssembly playground

[Open the playground](https://kevinwang15.github.io/mermaidrender/) to edit a diagram or open a local Mermaid file. Preview, copy or download a PNG. A web worker runs the bundled Mermaid JavaScript in the browser and passes its SVG to the same Rust renderer compiled to WebAssembly.

### Fidelity Inspector

Check how labels and lines will look before you export. The [Fidelity Inspector](https://kevinwang15.github.io/mermaidrender/#fidelity) shows the browser's SVG next to the PNG rendered by Rust. Both use the same Mermaid layout, canvas dimensions, padding and theme.

<a href="https://kevinwang15.github.io/mermaidrender/#fidelity">
  <picture>
    <source media="(max-width: 600px)" srcset="docs/screenshots/fidelity-inspector-mobile.png">
    <img src="docs/screenshots/fidelity-inspector.png" alt="Fidelity Inspector compares the browser SVG and WebAssembly PNG of the same colorful Mermaid mind map at matching zoom levels.">
  </picture>
</a>

Try the [mind map](examples/mindmap.mmd) with the **Redux color** theme at **2×**. Switch between three views to check the result.

- **Side by side** links zoom and scrolling so you can inspect the same detail in both images.
- **Onion skin** colors the browser SVG blue and the Wasm PNG red. Drag the slider to blend the layers. Overlapping lines appear purple.
- **Difference** shows matching colors in black. Brighter areas show larger differences at the current display zoom. Browser fonts, antialiasing and image scaling can all affect the comparison.

Use **Download SVG** in the inspector to save the vector image. Labels remain text and use the viewer's fonts. The CLI and HTTP service export PNG.

### Run the playground locally

Run these commands and open [localhost:8080](http://localhost:8080).

```sh
rustup target add wasm32-unknown-unknown
./scripts/build-web.sh
python3 -m http.server --bind 127.0.0.1 -d web 8080
```

## Development

Run `cargo test --locked` to exercise real PNG rendering, CLI pipes, invalid source, theme isolation and HTTP requests. Run `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --check` before committing.

Only refreshing the vendored Mermaid assets requires Node.js and npm. Run the following from the repository root to reproduce the pinned files.

```sh
cd js
npm ci --ignore-scripts
npm run vendor
```

## License

[MIT](LICENSE). See [third-party notices](THIRD_PARTY_NOTICES.md) for Mermaid, the fonts and the rendering engine.
