import fs from "node:fs";
import path from "node:path";

const root = "D:/Vlad Myahlov/Molecule-lab/apps/desktop";

// 1. Fix Rust import
const rustPath = path.join(root, "src-tauri/src/chem_bridge.rs");
let rust = fs.readFileSync(rustPath, "utf8");
rust = rust.replace(
  "use chematic_perception::add_hydrogens;",
  "use chematic_perception::hydrogen::add_hydrogens;"
);
fs.writeFileSync(rustPath, rust, "utf8");

// 2. Revert accidental identifier translation in TS
const files = ["src/main.tsx", "src/molecule-view.tsx", "src/result-view.tsx", "src/transport.ts"];
for (const rel of files) {
  const fp = path.join(root, rel);
  if (!fs.existsSync(fp)) continue;
  let txt = fs.readFileSync(fp, "utf8");
  txt = txt.split("double_связь").join("double_bond");
  txt = txt.split("связей").join("bonds");
  txt = txt.split("связь").join("bond");
  fs.writeFileSync(fp, txt, "utf8");
}
console.log("patch_fix applied");