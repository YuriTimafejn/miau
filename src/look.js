// The studio window: each part of the pet gets its own colour and pattern.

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
// Keys follow `miau_core::Pet`.
const PETS = [
  ["cat", "Gato"],
  ["dog", "Cachorro"],
];
// Keys follow `miau_core::Look`. A fur has colour and pattern; the others only colour.
const PARTS = [
  { key: "ears", title: "Orelhas", fur: true, colors: FUR_COLORS },
  { key: "body", title: "Corpo e cabeça", fur: true, colors: FUR_COLORS },
  { key: "tail_tip", title: "Ponta do rabo", fur: true, colors: FUR_COLORS },
  { key: "paws", title: "Patas", fur: true, colors: FUR_COLORS },
  { key: "chest", title: "Peito", dogTitle: "Peito e focinho", fur: false, colors: FUR_COLORS },
  { key: "eyes", title: "Olhos", fur: false, colors: EYE_COLORS },
];

let cat;
let wardrobe;
let latest;
let look;
let custom;
let pet;
let breeds = [];
let breed;
const refreshers = [];

function report(error, action = "salvar") {
  const problem = document.getElementById("problem");
  problem.textContent = `Não foi possível ${action}: ${error}`;
  problem.hidden = false;
}

function refresh() {
  refreshers.forEach((one) => one());
}

function show(view) {
  look = view.look;
  custom = view.custom;
  pet = view.pet;
  breed = view.breed;
  paint(cat, view);
  dress(cat, view);
  wardrobe.show(view);
  latest = view;
  refresh();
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
  const legend = element("legend", { textContent: part.title });
  if (part.dogTitle) {
    refreshers.push(() => (legend.textContent = pet === "dog" ? part.dogTitle : part.title));
  }
  return element("fieldset", {}, [
    legend,
    element("div", { className: "row" }, controls),
  ]);
}

// Both looks come from the same Rust struct, so their keys are in the same order.
function sameLook(one, other) {
  return JSON.stringify(one) === JSON.stringify(other);
}

// `choose` returns the look of the button, or nothing while there is none to offer.
function lookButton(label, click) {
  const button = element("button", { type: "button", className: "coat", textContent: label });
  button.addEventListener("click", click);
  return button;
}

// Pressed when the pet has this look; disabled while there is no look to offer.
function markOffered(button, offered) {
  button.disabled = !offered;
  button.setAttribute("aria-pressed", Boolean(offered) && sameLook(offered, look));
}

function coatButton(label, choose) {
  const button = lookButton(label, () => save(choose()));
  refreshers.push(() => markOffered(button, choose()));
  return button;
}

function petButton([value, label]) {
  const button = element("button", { type: "button", className: "coat", textContent: label });
  button.addEventListener("click", () => send("set_pet", { pet: value }));
  refreshers.push(() => button.setAttribute("aria-pressed", pet === value));
  return button;
}

// One row of ready coats for each pet; only the row of the pet on the desk is seen.
function coatRow([value], presets) {
  const buttons = presets
    .filter(([owner]) => owner === value)
    .map(([, label, preset]) => coatButton(label, () => preset));
  const row = element("div", { className: "row" }, [
    ...buttons,
    coatButton("Personalizado", () => custom),
  ]);
  refreshers.push(() => (row.hidden = pet !== value || (value === "dog" && Boolean(chosenBreed()))));
  return row;
}

// The breed on the dog. None for the mutt, or when the mod of the breed is off.
function chosenBreed() {
  return breeds.find((one) => one.id === breed);
}

// The breeds come from mods. Their options and coats are made again only when the list or the
// choice changes: a new publish, such as a dancing mod, must not close an open list.
function breedControls() {
  const select = element("select", { id: "breed" });
  select.addEventListener("change", () => send("set_breed", { id: select.value || null }));
  const node = element("div", { className: "row" }, [
    element("label", { htmlFor: select.id, textContent: "Raça" }),
    select,
  ]);
  let listed;
  refreshers.push(() => {
    if (listed !== breeds) {
      listed = breeds;
      const options = [{ id: "", name: "Vira-lata" }, ...breeds];
      select.replaceChildren(
        ...options.map(({ id, name }) => element("option", { value: id, textContent: name })),
      );
    }
    select.value = chosenBreed()?.id ?? "";
    node.hidden = pet !== "dog";
  });
  return node;
}

function breedCoatRow() {
  const row = element("div", { className: "row" });
  let shown;
  let buttons = [];
  refreshers.push(() => {
    const chosen = chosenBreed();
    if (shown !== chosen) {
      shown = chosen;
      const coats = (chosen?.coats ?? []).map(({ name, look: coat }) => [
        lookButton(name, () => send("set_coat", { look: coat })),
        () => coat,
      ]);
      buttons = [...coats, [lookButton("Personalizado", () => save(custom)), () => custom]];
      row.replaceChildren(...buttons.map(([button]) => button));
    }
    buttons.forEach(([button, offered]) => markOffered(button, offered()));
    row.hidden = pet !== "dog" || !chosen;
  });
  return row;
}

async function loadBreeds() {
  breeds = await window.__TAURI__.core.invoke("list_breeds");
  if (latest) refresh();
}

async function loadWardrobe() {
  wardrobe = createWardrobe(await window.__TAURI__.core.invoke("list_items"), send);
  document.getElementById("clothes").replaceChildren(...wardrobe.nodes);
  if (latest) wardrobe.show(latest);
}

// Turning a mod on or off changes the items, and a failed mod shows why.
async function loadMods() {
  const list = await window.__TAURI__.core.invoke("list_mods");
  const actions = { toggle: toggleMod, install: installMod };
  document.getElementById("mods").replaceChildren(...createModList(list, actions));
}

// A mod brings items and breeds as well as its own line.
async function loadFromMods() {
  await loadWardrobe();
  await loadBreeds();
  await loadMods();
}

async function toggleMod(id, enabled) {
  try {
    await window.__TAURI__.core.invoke("set_mod", { id, enabled });
    await loadFromMods();
  } catch (error) {
    report(error);
  }
}

async function installMod() {
  document.getElementById("problem").hidden = true;
  try {
    if (await window.__TAURI__.core.invoke("install_mod")) await loadFromMods();
  } catch (error) {
    report(error, "instalar o mod");
  }
}

async function start() {
  const { core, event } = window.__TAURI__;
  cat = await loadCat(document.getElementById("preview"));
  const presets = await core.invoke("look_presets");
  document.getElementById("pets").append(...PETS.map(petButton));
  document.getElementById("pets").after(breedControls());
  document.getElementById("presets").append(
    ...PETS.map((one) => coatRow(one, presets)),
    breedCoatRow(),
  );
  document.getElementById("parts").append(...PARTS.map(partSection));
  await loadWardrobe();
  await loadBreeds();
  await loadMods();
  await event.listen("mods", () => loadFromMods().catch(report));
  await event.listen("settings", ({ payload }) => show(payload));
  show(await core.invoke("current_settings"));
}

start().catch(report);
