// Gathers the example mods that go inside the app, with only the files that the app reads.
// Runs before `tauri dev` and `tauri build`.

import { cpSync, existsSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const SHIPPED = ["mod.json", "plugin.wasm", "items", "breeds"];
// A mod with one of these has logic, which must be compiled into plugin.wasm first.
const SOURCES = ["Cargo.toml", "plugin.js", "plugin.py"];

// Returns the mods left out because they are not compiled.
export function stageMods(examples, target) {
  for (const old of readdirSync(target)) {
    if (old !== ".gitkeep") rmSync(join(target, old), { recursive: true });
  }
  const skipped = [];
  for (const mod of readdirSync(examples, { withFileTypes: true })) {
    if (!mod.isDirectory()) continue;
    const has = (name) => existsSync(join(examples, mod.name, name));
    if (SOURCES.some(has) && !has("plugin.wasm")) {
      skipped.push(mod.name);
      continue;
    }
    for (const name of SHIPPED.filter(has)) {
      cpSync(join(examples, mod.name, name), join(target, mod.name, name), { recursive: true });
    }
  }
  return skipped.sort();
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const root = fileURLToPath(new URL("..", import.meta.url));
  const skipped = stageMods(join(root, "examples/mods"), join(root, "src-tauri/bundled-mods"));
  for (const name of skipped) {
    console.warn(`miau: o mod ${name} não vai no app, porque não foi compilado (veja docs/mods.md)`);
  }
}
