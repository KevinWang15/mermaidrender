import { clearInspector, showInspector } from "./inspector.js";

const examples = {
  Flowchart: `flowchart TD
  A([Push code]) --> B{Tests pass?}
  B -->|Yes| C[Deploy]
  B -->|No| D[Fix issues]
  D --> A

  style A fill:#def,stroke:#47f,color:#248
  style C fill:#dfe,stroke:#1a8,color:#064
  style D fill:#fed,stroke:#d83,color:#742`,
  Sequence: `sequenceDiagram
    autonumber
    participant Client as 客户端
    participant Server as mermaidrender
    participant Engine as QuickJS
    Client->>Server: POST /render
    Server->>Engine: Mermaid source
    Engine-->>Server: SVG layout
    Server-->>Client: PNG 图片`,
  Classes: `classDiagram
    Animal <|-- Cat
    Animal <|-- Dog
    Animal : +String name
    Cat : +meow()
    Dog : +bark()`,
  State: `stateDiagram-v2
    [*] --> Draft
    Draft --> Review
    Review --> Draft: Revise
    Review --> Published: Approve
    Published --> [*]`,
  Pie: `pie showData
    title Weekly reading
    "Science" : 12
    "Travel" : 7
    "Fiction" : 16
    "History" : 9`,
  Mindmap: `mindmap
  root((Launch))
    Design
      Research
      Prototype
    Build
      Code
      Test
    Publish
      Docs
      Demo`,
  Timeline: `timeline
    title Project timeline
    January : Research
    February : Prototype
             : Testing
    March : Launch`,
};

const commands = {
  install: "cargo install --locked --git https://github.com/KevinWang15/mermaidrender",
  cli: "mermaidrender 'flowchart LR; A[Source] --> B[Build] --> C[Ship]' --scale 2 -o diagram.png",
  http: "mermaidrender serve --port 3000 --workers 2\n\n# In a second terminal\ncurl -fsS http://127.0.0.1:3000/render --data-binary @diagram.mmd -o diagram.png",
};

const $ = id => document.getElementById(id);
const source = $("source");
const preview = $("result");
let worker, delay, timeout, imageUrl, currentPng, toastTimer;
let revision = 0;

function notify(text) {
  clearTimeout(toastTimer);
  $("toast").textContent = text;
  $("toast").hidden = false;
  toastTimer = setTimeout(() => { $("toast").hidden = true; }, 2800);
}

function syncScroll() {
  $("syntax").scrollTop = $("lines").scrollTop = source.scrollTop;
  $("syntax").scrollLeft = source.scrollLeft;
}

// Paint syntax behind the native textarea. Treat every label as plain text.
function highlight() {
  const text = source.value;
  const lines = text.split("\n");
  $("lines").textContent = lines.map((_, i) => i + 1).join("\n");
  const fragment = document.createDocumentFragment();
  const pattern = /(%%[^\n]*)|(\b(?:graph|flowchart|LR|TD|TB|RL|BT|style|classDef|sequenceDiagram|participant|autonumber|stateDiagram-v2|classDiagram|pie|title|mindmap|timeline|as|showData)\b)|(--?>>?|==>|-\.->|<\|--)|(\[[^\]\n]*\]|\{[^}\n]*\}|"[^"\n]*"|\|[^|\n]*\|)/g;
  let start = 0;
  for (const match of text.matchAll(pattern)) {
    fragment.append(text.slice(start, match.index));
    const span = document.createElement("span");
    span.className = match[1] ? "comment" : match[2] ? "keyword" : match[3] ? "link" : "label";
    span.textContent = match[0];
    fragment.append(span);
    start = match.index + match[0].length;
  }
  fragment.append(text.slice(start) + "\u200b");
  $("syntax").replaceChildren(fragment);
  syncScroll();
}

function state(value, label) {
  $("status").dataset.state = value;
  $("status").textContent = label;
  $("save").disabled = $("copyPng").disabled = $("enlarge").disabled = value !== "ready";
}

function fail(message) {
  clearTimeout(timeout);
  preview.hidden = true;
  $("details").textContent = $("timing").textContent = "";
  $("error").hidden = false;
  $("error").textContent = message;
  clearInspector("Fix the diagram above to resume the comparison.");
  state("failed", "Render failed");
}

function resetWorker(message) {
  worker?.terminate();
  worker = null;
  fail(message);
}

function receive({ data }) {
  if (data.fatal) return resetWorker(data.fatal);
  if (data.id !== revision) return;
  clearTimeout(timeout);
  if (data.error) return fail(data.error);
  if (imageUrl) URL.revokeObjectURL(imageUrl);
  currentPng = data.png;
  imageUrl = URL.createObjectURL(currentPng);
  preview.onload = () => {
    if (data.id !== revision) return;
    $("error").hidden = true;
    $("stage").classList.toggle("transparent", $("transparent").checked);
    preview.hidden = false;
    $("details").textContent = `${preview.naturalWidth} × ${preview.naturalHeight} px · ${(currentPng.size / 1024).toFixed(1)} KB`;
    $("timing").textContent = data.ms + " ms";
    state("ready", "Rendered");
    showInspector(data, imageUrl);
  };
  preview.src = imageUrl;
}

function render() {
  if (!$("padding").checkValidity() || !$("padding").value) return fail("Enter a padding value from 0 to 4096.");
  if (!worker) {
    worker = new Worker("./worker.js");
    worker.onmessage = receive;
    worker.onerror = () => resetWorker("Could not start the renderer. Reload the page to retry.");
  }
  worker.postMessage({
    id: revision, source: source.value, theme: $("theme").value,
    scale: Number($("scale").value), padding: Number($("padding").value),
    background: $("transparent").checked ? "transparent" : null,
  });
  timeout = setTimeout(() => resetWorker("Render timed out. Try a smaller diagram or scale."), 30000);
}

function schedule(ms = 0) {
  revision++;
  clearInspector();
  clearTimeout(timeout);
  clearTimeout(delay);
  state("busy", worker ? "Rendering…" : "Loading…");
  delay = setTimeout(render, ms);
}

function loadSource(text) {
  source.value = text;
  source.scrollTop = source.scrollLeft = 0;
  highlight();
  schedule();
}

source.oninput = () => { highlight(); schedule(250); };
source.onscroll = syncScroll;
for (const id of ["theme", "scale", "padding", "transparent"]) {
  $(id).oninput = () => schedule(80);
}
for (const name of Object.keys(examples)) $("example").add(new Option(name, name));
$("example").onchange = event => {
  loadSource(examples[event.target.value]);
  event.target.value = "";
};
$("open").onclick = () => $("file").click();
$("file").onchange = async event => {
  const file = event.target.files[0];
  event.target.value = "";
  if (!file) return;
  if (file.size > 200000) return notify("Choose a Mermaid file under 200 KB.");
  try { loadSource(await file.text()); }
  catch { notify("Could not read this file."); }
};

async function copy(value, message) {
  try {
    if (typeof value === "string") await navigator.clipboard.writeText(value);
    else await navigator.clipboard.write([new ClipboardItem({ "image/png": value })]);
    notify(message);
  } catch {
    notify("Clipboard unavailable. Check your browser permissions.");
  }
}
$("copySource").onclick = () => copy(source.value, "Source copied");
$("copyCommand").onclick = () => copy($("command").textContent, "Command copied");
$("copyPng").onclick = () => copy(currentPng, "PNG copied");
$("save").onclick = () => {
  const link = document.createElement("a");
  link.href = imageUrl;
  link.download = "diagram.png";
  link.click();
};
const large = $("zoom").querySelector("img");
$("enlarge").onclick = () => {
  large.src = imageUrl;
  large.classList.remove("full");
  $("zoom").showModal();
};
large.onclick = () => large.classList.toggle("full");
for (const tab of $("tabs").children) {
  tab.onclick = () => {
    for (const other of $("tabs").children) other.setAttribute("aria-pressed", String(tab === other));
    $("command").textContent = commands[tab.dataset.mode];
  };
}
$("command").textContent = commands.install;
loadSource(examples.Flowchart);
