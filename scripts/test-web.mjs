// Exercise the packaged worker with local assets and compare to native PNGs.
// Only the worker messaging and fetch APIs are supplied by this Node harness.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createContext, runInContext } from "node:vm";

const read = path => readFileSync(new URL("../web/" + path, import.meta.url));
const worker = createContext({
  Blob, TextDecoder, TextEncoder, performance,
  importScripts: (...paths) => paths.forEach(load),
  fetch: async path => new Response(read(path)),
});
function load(path) {
  runInContext(read(path).toString(), worker, { filename: path });
}
load("worker.js");

async function render(data) {
  const response = new Promise(resolve => { worker.postMessage = resolve; });
  await worker.onmessage({ data });
  const result = await response;
  assert.ok(result.png, result.error || result.fatal);
  assert.equal(result.id, data.id);
  assert.equal(result.svg.type, "image/svg+xml");

  const png = Buffer.from(await result.png.arrayBuffer());
  const svg = await result.svg.text();
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  const w = width / data.scale;
  const h = height / data.scale;
  const p = data.padding;
  assert.ok(svg.startsWith(`<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}" viewBox="0 0 ${w} ${h}">`));
  assert.ok(svg.includes(`<svg x="${p}" y="${p}" width="${w - 2*p}" height="${h - 2*p}">`));
  assert.match(svg, /<text\b/);
  return { png, svg, paper: result.paper };
}

for (const [name, theme, paper] of [["pipeline", "default", "#ffffff"], ["sequence", "dark", "#13141f"]]) {
  const source = read("../examples/" + name + ".mmd").toString();
  const result = await render({ id: name, source, theme, scale: 2, padding: 8 });
  assert.ok(result.png.equals(read("../examples/" + name + ".png")), name + " differs from the CLI");
  assert.equal(result.paper, paper);
  assert.ok(result.svg.includes(`<rect width="100%" height="100%" fill="${paper}"/>`));
  console.log(name + " matched the CLI and SVG viewport");
}

const transparent = await render({
  id: "transparent", source: "---\nconfig:\n  theme: dark\n---\nflowchart LR; A-->B",
  theme: "default", background: "transparent", scale: 3, padding: 23,
});
assert.equal(transparent.paper, "#13141f");
assert.doesNotMatch(transparent.svg, /<rect width="100%" height="100%"/);
