import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { test } from "node:test";

import { local, t } from "../src/i18n.js";

const LANGUAGES = ["pt", "en", "es", "it", "fr"];
const read = (file) => readFileSync(new URL(`../${file}`, import.meta.url), "utf8");
const texts = JSON.parse(read("src/i18n/en.json"));
const SAME_EVERYWHERE = ["Border Collie", "Labrador", "Pinscher", "Shiba"];

// Every quoted key in the pages and in the app must exist: a wrong one would be shown as it is.
// The Rust tests check that each language has the same keys.
test("only texts that exist are asked for", () => {
  const root = new URL("..", import.meta.url);
  const files = globSync(["src/*.{js,html}", "{core,host,src-tauri}/src/*.rs"], { cwd: root });
  const sources = files.map(read);
  const prefixes = new Set(Object.keys(texts).map((key) => key.split(".")[0]));
  const asked = sources
    .flatMap((source) => [...source.matchAll(/"([a-z]+)\.([a-z_]+)"/g)])
    .filter(([, prefix]) => prefixes.has(prefix))
    .map(([, prefix, name]) => `${prefix}.${name}`);
  assert.ok(asked.length > 80, `only ${asked.length} keys found`);
  assert.deepEqual(asked.filter((key) => !(key in texts)), []);
});

test("items, breeds and mods of the app have every language", () => {
  const files = globSync(["items/*/item.json", "examples/mods/*/**/{mod,item,breed}.json"], {
    cwd: new URL("..", import.meta.url),
    exclude: (path) => path.includes("target"),
  });
  assert.ok(files.length > 15, `only ${files.length} files found`);
  const visit = (file, value, key) => {
    if (Array.isArray(value)) return value.forEach((one) => visit(file, one, key));
    if (["name", "label", "description"].includes(key)) {
      // A proper name is the same everywhere and stays plain.
      if (typeof value === "string") return assert.ok(SAME_EVERYWHERE.includes(value), `${file}: ${value}`);
      return assert.deepEqual(Object.keys(value).sort(), [...LANGUAGES].sort(), file);
    }
    if (typeof value === "object") Object.entries(value).forEach(([name, one]) => visit(file, one, name));
  };
  files.forEach((file) => visit(file, JSON.parse(read(file)), ""));
});

test("a text without a translation falls back to what there is", () => {
  assert.equal(local("Shiba"), "Shiba");
  assert.equal(local({ pt: "Gorro", en: "Beanie" }), "Beanie");
  assert.equal(local({ it: "Cappello" }), "Cappello");
  assert.equal(local(undefined), "");
  assert.equal(t("missing.key"), "missing.key");
  assert.equal(t("missing.key", "disk full"), "missing.key disk full");
});
