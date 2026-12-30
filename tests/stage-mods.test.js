import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { test } from "node:test";

import { stageMods } from "../scripts/stage-mods.js";

function folder(t, files) {
  const root = mkdtempSync(join(tmpdir(), "miau-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  for (const file of files) {
    mkdirSync(dirname(join(root, file)), { recursive: true });
    writeFileSync(join(root, file), "x");
  }
  return root;
}

const list = (root) => readdirSync(root, { recursive: true }).map((one) => one.replaceAll("\\", "/")).sort();

test("only the files that the app reads go inside it", (t) => {
  const examples = folder(t, [
    "laco/mod.json",
    "laco/plugin.wasm",
    "laco/Cargo.toml",
    "laco/src/lib.rs",
    "laco/items/laco/item.json",
    "racas/mod.json",
    "racas/breeds/shiba/breed.json",
    "build-scripts.sh",
  ]);
  const target = folder(t, [".gitkeep", "velho/mod.json"]);

  assert.deepEqual(stageMods(examples, target), []);
  assert.deepEqual(list(target), [
    ".gitkeep",
    "laco",
    "laco/items",
    "laco/items/laco",
    "laco/items/laco/item.json",
    "laco/mod.json",
    "laco/plugin.wasm",
    "racas",
    "racas/breeds",
    "racas/breeds/shiba",
    "racas/breeds/shiba/breed.json",
    "racas/mod.json",
  ]);
});

test("a mod whose logic was not compiled is left out and reported", (t) => {
  const examples = folder(t, ["pausa/mod.json", "pausa/plugin.py", "conta/mod.json", "conta/Cargo.toml"]);
  const target = folder(t, [".gitkeep"]);

  assert.deepEqual(stageMods(examples, target), ["conta", "pausa"]);
  assert.deepEqual(list(target), [".gitkeep"]);
});
