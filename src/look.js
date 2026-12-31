// The studio window: each part of the pet gets its own colour and pattern.

import { dress, loadCat, paint } from "./art.js";
import { colorPicker, element } from "./dom.js";
import { currentLanguage, loadTexts, local, t, translatePage } from "./i18n.js";
import { createModList } from "./mod-list.js";
import { createWardrobe } from "./wardrobe.js";

// Names are keys of the texts.
const FUR_COLORS = [
  ["color.orange", "#f4a259"],
  ["color.cream", "#ffe8cc"],
  ["color.white", "#ffffff"],
  ["color.gray", "#a7adba"],
  ["color.black", "#45414f"],
  ["color.brown", "#8a5a3c"],
  ["color.pink", "#f7b2c4"],
  ["color.blue", "#9bc4e8"],
];
const EYE_COLORS = [
  ["color.hazel", "#4a2f22"],
  ["color.yellow", "#ffd84d"],
  ["color.green", "#8fd66b"],
  ["color.blue", "#3f6fb5"],
  ["color.gray", "#353a46"],
];
const PATTERNS = [
  ["solid", "pattern.solid"],
  ["striped", "pattern.striped"],
  ["patched", "pattern.patched"],
];
// Keys follow `miau_core::Pet`.
const PETS = [
  ["cat", "pet.cat"],
  ["dog", "pet.dog"],
];
// Keys follow `miau_core::Look`. A fur has colour and pattern; the others only colour.
const PARTS = [
  { key: "ears", title: "part.ears", fur: true, colors: FUR_COLORS },
  { key: "body", title: "part.body", fur: true, colors: FUR_COLORS },
  { key: "tail_tip", title: "part.tail_tip", fur: true, colors: FUR_COLORS },
  { key: "paws", title: "part.paws", fur: true, colors: FUR_COLORS },
  { key: "chest", title: "part.chest", dogTitle: "part.chest_dog", fur: false, colors: FUR_COLORS },
  { key: "eyes", title: "part.eyes", fur: false, colors: EYE_COLORS },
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

function report(error, failure = "studio.save_failed") {
  const problem = document.getElementById("problem");
  problem.textContent = t(failure, error);
  problem.hidden = false;
}

function refresh() {
  refreshers.forEach((one) => one());
}

function show(view) {
  // Every text of the window is made once: another language makes the window again.
  if (view.locale !== currentLanguage()) return location.reload();
  look = view.look;
  custom = view.custom;
  pet = view.pet;
  breed = view.breed;
  paint(cat, view);
  dress(cat, view);
  wardrobe.show(view);
  showSize(view.size);
  latest = view;
  refresh();
}

// While the bar is dragged, an older answer must not pull it back.
let resizing = false;

function showSize(percent) {
  const bar = document.getElementById("size");
  if (!resizing) bar.value = percent;
  document.getElementById("size-value").textContent = `${bar.value}%`;
}

function watchSize() {
  const bar = document.getElementById("size");
  bar.setAttribute("aria-label", t("studio.size"));
  bar.addEventListener("input", () => {
    resizing = true;
    showSize(bar.value);
    send("set_size", { percent: Number(bar.value) });
  });
  bar.addEventListener("change", () => (resizing = false));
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
  const title = t(part.title);
  const swatches = part.colors.map(([key, color]) => {
    const name = t(key);
    const swatch = element("button", { type: "button", className: "swatch", title: name });
    swatch.setAttribute("aria-label", `${title}: ${name}`);
    swatch.style.background = color;
    swatch.addEventListener("click", () => save(withColor(part, color)));
    refreshers.push(() => swatch.setAttribute("aria-pressed", colorOf(part) === color));
    return swatch;
  });
  const names = { name: t("studio.other_color_of", title), title: t("studio.other_color") };
  const picker = colorPicker(names, (color) => save(withColor(part, color)));
  refreshers.push(() => (picker.value = colorOf(part)));
  return [...swatches, picker];
}

function patternControl({ key, title }) {
  const options = PATTERNS.map(([value, label]) => element("option", { value, textContent: t(label) }));
  const select = element("select", {}, options);
  select.setAttribute("aria-label", t("studio.pattern_of", t(title)));
  select.addEventListener("change", () => save(withFur(key, { pattern: select.value })));
  refreshers.push(() => (select.value = look[key].pattern));
  return select;
}

function partSection(part) {
  const controls = colorControls(part);
  if (part.fur) controls.push(patternControl(part));
  const legend = element("legend", { textContent: t(part.title) });
  if (part.dogTitle) {
    refreshers.push(() => (legend.textContent = t(pet === "dog" ? part.dogTitle : part.title)));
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
  const button = element("button", { type: "button", className: "coat", textContent: t(label) });
  button.addEventListener("click", () => send("set_pet", { pet: value }));
  refreshers.push(() => button.setAttribute("aria-pressed", pet === value));
  return button;
}

// One row of ready coats for each pet; only the row of the pet on the desk is seen.
function coatRow([value], presets) {
  const buttons = presets
    .filter(([owner]) => owner === value)
    .map(([, label, preset]) => coatButton(t(label), () => preset));
  const row = element("div", { className: "row" }, [
    ...buttons,
    coatButton(t("studio.custom"), () => custom),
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
    element("label", { htmlFor: select.id, textContent: t("studio.breed") }),
    select,
  ]);
  let listed;
  refreshers.push(() => {
    if (listed !== breeds) {
      listed = breeds;
      const options = [{ id: "", name: t("studio.mutt") }, ...breeds];
      select.replaceChildren(
        ...options.map(({ id, name }) => element("option", { value: id, textContent: local(name) })),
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
        lookButton(local(name), () => send("set_coat", { look: coat })),
        () => coat,
      ]);
      buttons = [...coats, [lookButton(t("studio.custom"), () => save(custom)), () => custom]];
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
    report(error, "studio.install_failed");
  }
}

async function start() {
  const { core, event } = window.__TAURI__;
  cat = await loadCat(document.getElementById("preview"));
  const first = await core.invoke("current_settings");
  await loadTexts(first.locale);
  translatePage();
  watchSize();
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
