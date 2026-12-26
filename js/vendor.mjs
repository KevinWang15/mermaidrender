// The official classic bundle includes all the standard diagrams, even offline.
import { copyFileSync } from "node:fs";
import { basename } from "node:path";

for (const file of ["dist/mermaid.min.js", "LICENSE", "THIRD_PARTY_NOTICES"]) {
  copyFileSync("node_modules/mermaid/" + file, "../assets/mermaid/" + basename(file));
}
