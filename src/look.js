// The studio window: each part of the cat gets its own colour and pattern.

import { dress, loadCat, paint } from "./art.js";
import { colorPicker, element } from "./dom.js";
import { createModList } from "./mod-list.js";
import { createWardrobe } from "./wardrobe.js";

const FUR_COLORS = [
  ["Laranja", "#f4a259"],
  ["Creme", "#ffe8cc"],
  ["Branco", "#ffffff"],
  ["Cinza", "#a7adba"],
  ["Preto", "#45414f"],
  ["Marrom", "#8a5a3c"],
  ["Rosa", "#f7b2c4"],
  ["Azul", "#9bc4e8"],
];
const EYE_COLORS = [
  ["Castanho", "#4a2f22"],
  ["Amarelo", "#ffd84d"],
  ["Verde", "#8fd66b"],
  ["Azul", "#3f6fb5"],
  ["Cinza", "#353a46"],
];
const PATTERNS = [
  ["solid", "Liso"],
  ["striped", "Listrado"],
  ["patched", "Malhado"],
];
// Keys follow `miau_core::Look`. A fur has colour and pattern; the others only colour.
const PARTS = [
  { key: "ears", title: "Orelhas", fur: true, colors: FUR_COLORS },
  { key: "body", title: "Corpo e cabeça", fur: true, colors: FUR_COLORS },
  { key: "tail_tip", title: "Ponta do rabo", fur: true, colors: FUR_COLORS },
  { key: "paws", title: "Patas", fur: true, colors: FUR_COLORS },
  { key: "chest", title: "Peito", fur: false, colors: FUR_COLORS },
  { key: "eyes", title: "Olhos", fur: false, colors: EYE_COLORS },
];

let cat;
let wardrobe;
let latest;
let look;
let custom;
const refreshers = [];

function report(error) {
  const problem = document.getElementById("problem");
  problem.textContent = `Não foi possível salvar: ${error}`;
  problem.hidden = false;
}

function show(view) {
  look = view.look;
  custom = view.custom;
  paint(cat, view);
  dress(cat, view);
  wardrobe.show(view);
  latest = view;
  refreshers.forEach((refresh) => refresh());
}

function send(command, values) {
  window.__TAURI__.core.invoke(command, values).catch(report);
}

function save(next) {
  send("set_look", { look: next });
}

function colorOf({ key, fur }) {
  return fur ? look[key].color : look[key];
}

function withFur(key, change) {
  return { ...look, [key]: { ...look[key], ...change } };
}

function withColor({ key, fur }, color) {
  return fur ? withFur(key, { color }) : { ...look, [key]: color };
}

function colorControls(part) {
  const swatches = part.colors.map(([name, color]) => {
    const swatch = element("button", { type: "button", className: "swatch", title: name });
    swatch.setAttribute("aria-label", `${part.title}: ${name}`);
    swatch.style.background = color;
    swatch.addEventListener("click", () => save(withColor(part, color)));
    refreshers.push(() => swatch.setAttribute("aria-pressed", colorOf(part) === color));
    return swatch;
  });
  const picker = colorPicker({ name: `${part.title}: outra cor`, title: "Outra cor" }, (color) =>
    save(withColor(part, color)),
  );
  refreshers.push(() => (picker.value = colorOf(part)));
  return [...swatches, picker];
}

function patternControl({ key, title }) {
  const options = PATTERNS.map(([value, label]) => element("option", { value, textContent: label }));
  const select = element("select", {}, options);
  select.setAttribute("aria-label", `${title}: padrão`);
  select.addEventListener("change", () => save(withFur(key, { pattern: select.value })));
  refreshers.push(() => (select.value = look[key].pattern));
  return select;
}

function partSection(part) {
  const controls = colorControls(part);
  if (part.fur) controls.push(patternControl(part));
  return element("fieldset", {}, [
    element("legend", { textContent: part.title }),
    element("div", { className: "row" }, controls),
  ]);
}

// Both looks come from the same Rust struct, so their keys are in the same order.
function sameLook(one, other) {
  return JSON.stringify(one) === JSON.stringify(other);
}

// `choose` returns the look of the button, or nothing while there is none to offer.
function coatButton(label, choose) {
  const button = element("button", { type: "button", className: "coat", textContent: label });
  button.addEventListener("click", () => save(choose()));
  refreshers.push(() => {
    const offered = choose();
    button.disabled = !offered;
    button.setAttribute("aria-pressed", Boolean(offered) && sameLook(offered, look));
  });
  return button;
}

async function loadWardrobe() {
  wardrobe = createWardrobe(await window.__TAURI__.core.invoke("list_items"), send);
  document.getElementById("clothes").replaceChildren(...wardrobe.nodes);
  if (latest) wardrobe.show(latest);
}

// Turning a mod on or off changes the items, and a failed mod shows why.
async function loadMods() {
  const list = await window.__TAURI__.core.invoke("list_mods");
  document.getElementById("mods").replaceChildren(...createModList(list, toggleMod));
}

async function toggleMod(id, enabled) {
  try {
    await window.__TAURI__.core.invoke("set_mod", { id, enabled });
    await loadWardrobe();
    await loadMods();
  } catch (error) {
    report(error);
  }
}

async function start() {
  const { core, event } = window.__TAURI__;
  cat = await loadCat(document.getElementById("preview"));
  const presets = await core.invoke("look_presets");
  document.getElementById("presets").append(
    ...presets.map(([label, preset]) => coatButton(label, () => preset)),
    coatButton("Personalizado", () => custom),
  );
  document.getElementById("parts").append(...PARTS.map(partSection));
  await loadWardrobe();
  await loadMods();
  await event.listen("mods", () => loadWardrobe().then(loadMods).catch(report));
  await event.listen("settings", ({ payload }) => show(payload));
  show(await core.invoke("current_settings"));
}

start().catch(report);
