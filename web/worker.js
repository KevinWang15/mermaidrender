// Both renderers consume the same Mermaid layout. The browser receives the
// SVG as an image blob, never as markup to insert into the page.
importScripts("./assets/mermaid.min.js", "./assets/render.js");

const load = async () => {
  const response = await fetch("./assets/mermaidrender.wasm");
  if (!response.ok) throw new Error("Could not load the WebAssembly renderer.");
  const { instance } = await WebAssembly.instantiate(await response.arrayBuffer());
  return instance.exports;
};

const ready = load();
ready.catch(error => postMessage({ fatal: error.message }));

// Mirror RenderOptions::color using Mermaid's resolved theme, including
// front matter. Transparent images use this matte only inside the inspector.
function themePaper(theme) {
  if (theme === "dark") return "#13141f";
  return ["classic-dark", "neo-dark", "redux-dark", "redux-dark-color"].includes(theme)
    ? "#333333" : "#ffffff";
}

function referenceImage(svg, png, scale, padding, fill) {
  // Use the actual PNG header so both images have exactly the same viewport.
  // Keep Mermaid's responsive root in a nested viewport at its logical size.
  const header = new DataView(png.buffer, png.byteOffset, 24);
  const width = header.getUint32(16);
  const height = header.getUint32(20);
  const w = width / scale;
  const h = height / scale;
  return new Blob([
    `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${w} ${h}">`,
    fill ? `<rect width="100%" height="100%" fill="${fill}"/>` : "",
    `<svg x="${padding}" y="${padding}" width="${w - 2 * padding}" height="${h - 2 * padding}">`,
    svg, "</svg></svg>",
  ], { type: "image/svg+xml" });
}

onmessage = async ({ data: { id, source, theme, scale, padding, background } }) => {
  try {
    const wasm = await ready;
    if (!source.trim()) throw new Error("Enter a Mermaid diagram to preview it.");
    const start = performance.now();
    const diagram = await renderDiagram(source, theme);
    const bytes = new TextEncoder().encode(JSON.stringify({ ...diagram, scale, padding, background }));
    // Both calls may grow WebAssembly memory, so refresh the view each time.
    const address = wasm.input_buffer(bytes.length);
    new Uint8Array(wasm.memory.buffer, address, bytes.length).set(bytes);
    const length = wasm.render_png();
    const output = new Uint8Array(wasm.memory.buffer, wasm.output_buffer(), Math.abs(length));
    if (length < 0) throw new Error(new TextDecoder().decode(output));
    const png = new Blob([output], { type: "image/png" });
    const paper = themePaper(diagram.theme);
    const svg = referenceImage(diagram.svg, output, scale, padding, background === "transparent" ? null : paper);
    postMessage({ id, png, svg, paper, ms: Math.round(performance.now() - start) });
  } catch (error) {
    postMessage({ id, error: error.message });
  }
};
