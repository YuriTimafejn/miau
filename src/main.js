import { dress, loadCat, paint } from "./art.js";
import { currentLanguage, loadTexts, t } from "./i18n.js";
import { createPetting } from "./petting.js";
import { drawPixelated } from "./pixel.js";

const TAP_MILLISECONDS = 110;
const BREATH_MILLISECONDS = 1200;
const PETTING_MILLISECONDS = 700;
const HEARTS_MILLISECONDS = 1500;
const BALLOON_MILLISECONDS = 4000;
const BEAT_MILLISECONDS = 450;

const stage = document.getElementById("stage");
const vector = document.getElementById("vector");
const canvas = document.getElementById("pixel");
const balloon = document.getElementById("balloon");
const releaseTimers = {};
const OPACITIES = { full: 1, three_quarters: 0.75, half: 0.5 };
let pixelStyle = false;
let visible = true;
let renderScheduled = false;
const petting = createPetting();
let breathing;
let beating;
let drawing = false;
let outdated = false;
// The key of a warning of the app. It stays until the app takes it away.
let notice = null;

// Several changes in the same instant make one frame. A hidden cat draws nothing.
function render(cat) {
  if (renderScheduled || !visible) return;
  renderScheduled = true;
  requestAnimationFrame(() => {
    renderScheduled = false;
    // The vector stays on top, invisible, so both styles share the same shapes to touch.
    vector.classList.toggle("unseen", pixelStyle);
    canvas.hidden = !pixelStyle;
    if (pixelStyle) redraw(cat);
  });
}

// The mouse moves faster than an image loads: draw one frame at a time, then the newest.
async function redraw(cat) {
  outdated = true;
  if (drawing) return;
  drawing = true;
  try {
    while (outdated) {
      outdated = false;
      await drawPixelated(cat, canvas);
    }
  } catch (error) {
    console.error("miau: pixel render failed", error);
  } finally {
    drawing = false;
  }
}

function setState(cat, name, active) {
  if (cat.classList.contains(name) === active) return;
  cat.classList.toggle(name, active);
  render(cat);
}

// Turns a state on and lets it go a moment later.
function press(cat, name, milliseconds = TAP_MILLISECONDS) {
  clearTimeout(releaseTimers[name]);
  setState(cat, name, true);
  releaseTimers[name] = setTimeout(() => setState(cat, name, false), milliseconds);
}

// Sets the CSS variables that the art reads, such as `--gaze-x`.
function setOffset(cat, name, { x, y }) {
  cat.style.setProperty(`--${name}-x`, `${x}px`);
  cat.style.setProperty(`--${name}-y`, `${y}px`);
  render(cat);
}

// Stroking the head for a moment is a caress.
function pet(cat, event) {
  if (cat.classList.contains("sleeping")) return;
  const overHead = Boolean(event.target.closest("#layer-head"));
  const caress = petting.move(event.timeStamp, { overHead, buttons: event.buttons });
  if (!caress) return;
  // One caress for the core and the mods, however long it lasts.
  if (!cat.classList.contains("petted")) {
    window.__TAURI__?.core.invoke("pet").catch((error) => console.error("miau: pet failed", error));
  }
  press(cat, "petted", PETTING_MILLISECONDS);
}

// Requests of a mod. The text is shown as text, never as markup.
function obey(cat, { kind, text }) {
  if (kind === "hearts") return press(cat, "loved", HEARTS_MILLISECONDS);
  showBalloon(text);
  releaseTimers.balloon = setTimeout(showNotice, BALLOON_MILLISECONDS);
}

// No text hides the balloon.
function showBalloon(text) {
  clearTimeout(releaseTimers.balloon);
  balloon.textContent = text ?? "";
  balloon.hidden = !text;
}

// Also hides the balloon when there is no warning.
function showNotice() {
  showBalloon(notice && t(notice));
}

function warn(key) {
  notice = key;
  showNotice();
}

async function follow(language) {
  if (!language || language === currentLanguage()) return;
  try {
    await loadTexts(language);
  } catch (error) {
    console.error("miau: could not read the texts", error);
    return;
  }
  if (notice) showNotice();
}

// A mod can make the cat dance. The beat is timed here, not in CSS, so the pixel style has it too.
function setDancing(cat, dancing) {
  if (cat.classList.contains("dancing") === dancing) return;
  clearInterval(beating);
  cat.classList.remove("beat");
  setState(cat, "dancing", dancing);
  if (!dancing) return;
  beating = setInterval(() => setState(cat, "beat", !cat.classList.contains("beat")), BEAT_MILLISECONDS);
}

function setSleeping(cat, sleeping) {
  clearInterval(breathing);
  cat.classList.remove("breath-in", "on-mouse");
  setState(cat, "sleeping", sleeping);
  if (!sleeping) return;
  breathing = setInterval(
    () => setState(cat, "breath-in", !cat.classList.contains("breath-in")),
    BREATH_MILLISECONDS,
  );
}

// Reaction shape comes from `miau_core::Reaction`.
function react(cat, { kind, value }) {
  switch (kind) {
    case "tap":
      // The right paw leaves the mouse to type.
      if (value === "right") cat.classList.remove("on-mouse");
      return press(cat, `tap-${value}`);
    case "looked":
      return setOffset(cat, "gaze", value);
    case "mouse_moved":
      cat.classList.add("on-mouse");
      return setOffset(cat, "mouse", value);
    case "click":
      cat.classList.add("on-mouse");
      return press(cat, `click-${value}`);
    case "fall_asleep":
      return setSleeping(cat, true);
    case "wake_up":
      return setSleeping(cat, false);
  }
}

function applySettings(cat, settings) {
  const { style, opacity, locale } = settings;
  follow(locale);
  paint(cat, settings);
  dress(cat, settings);
  setDancing(cat, settings.dancing ?? false);
  pixelStyle = style === "pixel";
  visible = settings.visible ?? true;
  stage.style.opacity = OPACITIES[opacity];
  render(cat);
}

async function start() {
  const cat = await loadCat(vector);
  render(cat);
  stage.addEventListener("mousemove", (event) => pet(cat, event));
  stage.addEventListener("mousedown", () => petting.reset());
  stage.addEventListener("contextmenu", (event) => event.preventDefault());

  // Absent when the page is previewed in a plain browser.
  const tauri = window.__TAURI__;
  if (!tauri) {
    window.previewReaction = (reaction) => react(cat, reaction);
    window.previewRequest = (request) => obey(cat, request);
    window.previewSettings = (settings) => applySettings(cat, settings);
    window.previewNotice = warn;
    return;
  }
  stage.addEventListener("mousedown", (event) => {
    if (event.button === 0) tauri.window.getCurrentWindow().startDragging();
    if (event.button === 2) tauri.core.invoke("open_menu");
  });
  await tauri.event.listen("cat", ({ payload }) => react(cat, payload));
  await tauri.event.listen("mod", ({ payload }) => obey(cat, payload));
  await tauri.event.listen("settings", ({ payload }) => applySettings(cat, payload));
  await tauri.event.listen("notice", ({ payload }) => warn(payload));
  applySettings(cat, await tauri.core.invoke("current_settings"));
}

start().catch((error) => console.error("miau: could not start", error));
