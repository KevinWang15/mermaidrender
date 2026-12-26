// Only load vector data in an image context. Never attach user-supplied SVG
// elements or links to the document.
const $ = id => document.getElementById(id);
const panel = $("fidelity");
const left = $("leftView");
const right = $("rightView");
const slider = $("onion-slider");
const svg = $("browserSvg");
const png = $("wasmPng");
const modes = panel.querySelectorAll("[data-view]");
let svgUrl;

function resize() {
  if (panel.dataset.state !== "ready") return;
  const zoom = Number($("inspectZoom").value);
  const ratio = zoom || Math.min(
    (left.clientWidth - 24) / png.naturalWidth,
    (left.clientHeight - 24) / png.naturalHeight,
  );
  panel.style.setProperty("--sheet-width", Math.round(png.naturalWidth * ratio) + "px");
  panel.style.setProperty("--sheet-height", Math.round(png.naturalHeight * ratio) + "px");
}

// The same pixel origin is used for both views, including on narrow screens
// where the two panes are stacked.
function syncScroll(from, to) {
  if (panel.dataset.mode !== "pair") return;
  if (to.scrollLeft !== from.scrollLeft) to.scrollLeft = from.scrollLeft;
  if (to.scrollTop !== from.scrollTop) to.scrollTop = from.scrollTop;
}

function switchMode(mode) {
  panel.dataset.mode = mode;
  for (const button of modes) button.setAttribute("aria-pressed", String(button.dataset.view === mode));
  left.setAttribute("aria-label", {
    pair: "Browser SVG", onion: "Onion skin overlay", diff: "Color difference",
  }[mode]);
  $("inspectHint").textContent = {
    pair: "Zoom and scrolling are linked.",
    onion: "Blue and red overlap in purple.",
    diff: "Text can vary with browser fonts.",
  }[mode];
  resize();
  syncScroll(left, right);
}

for (const button of modes) button.onclick = () => switchMode(button.dataset.view);
slider.oninput = () => {
  panel.style.setProperty("--blend", slider.value / 100);
  $("onion-val").textContent = slider.value + "%";
  slider.setAttribute("aria-valuetext", slider.value + "% WebAssembly PNG");
};
$("inspectZoom").onchange = resize;
new ResizeObserver(resize).observe(left);
left.onscroll = () => syncScroll(left, right);
right.onscroll = () => syncScroll(right, left);
switchMode("pair");

$("saveSvg").onclick = () => {
  if (!svgUrl) return;
  const link = document.createElement("a");
  link.href = svgUrl;
  link.download = "diagram.svg";
  link.click();
};

export function clearInspector(message = "Rendering diagram…") {
  if (svgUrl) URL.revokeObjectURL(svgUrl);
  svgUrl = null;
  for (const image of [svg, png, $("overlayPng")]) image.removeAttribute("src");
  panel.dataset.state = "busy";
  $("saveSvg").disabled = true;
  $("inspectMessage").textContent = message;
  $("inspectSize").textContent = $("svgSize").textContent = $("pngSize").textContent = "";
}

export async function showInspector(data, pngUrl) {
  const url = URL.createObjectURL(data.svg);
  svgUrl = url;
  svg.src = url;
  png.src = $("overlayPng").src = pngUrl;
  try {
    await Promise.all([svg.decode(), png.decode()]);
    if (url !== svgUrl) return; // A newer render replaced this one.
    if (svg.naturalWidth !== png.naturalWidth || svg.naturalHeight !== png.naturalHeight) {
      throw new Error("The image dimensions differ.");
    }
  } catch {
    if (url === svgUrl) clearInspector("The browser could not load a matching SVG preview.");
    return;
  }
  panel.style.setProperty("--paper", data.paper);
  panel.classList.toggle("dark-paper", data.paper !== "#ffffff");
  $("inspectSize").textContent = png.naturalWidth + " × " + png.naturalHeight + " px";
  $("svgSize").textContent = (data.svg.size / 1024).toFixed(1) + " KB";
  $("pngSize").textContent = (data.png.size / 1024).toFixed(1) + " KB";
  $("saveSvg").disabled = false;
  panel.dataset.state = "ready";
  $("inspectMessage").textContent = "";
  resize();
}
