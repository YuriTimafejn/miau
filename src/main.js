import { drawPixelated } from "./pixel.js";

const TAP_MILLISECONDS = 110;
const BREATH_MILLISECONDS = 1200;
const STYLE_KEY = "miau.style";

const stage = document.getElementById("stage");
const vector = document.getElementById("vector");
const canvas = document.getElementById("pixel");
const releaseTimers = {};
let breathing;
let drawing = false;
let outdated = false;

async function loadCat() {
  const response = await fetch("art/cat.svg");
  if (!response.ok) throw new Error(`cat art not found: ${response.status}`);
  vector.innerHTML = await response.text();
  return vector.querySelector("svg");
}

function isPixelStyle() {
  return localStorage.getItem(STYLE_KEY) === "pixel";
}

function render(cat) {
  const pixel = isPixelStyle();
  vector.hidden = pixel;
  canvas.hidden = !pixel;
  if (pixel) redraw(cat);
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
  cat.classList.toggle(name, active);
  render(cat);
}

// Turns a state on and lets it go a moment later.
function press(cat, name) {
  clearTimeout(releaseTimers[name]);
  setState(cat, name, true);
  releaseTimers[name] = setTimeout(() => setState(cat, name, false), TAP_MILLISECONDS);
}

function moveMouse(cat, { x, y }) {
  cat.style.setProperty("--mouse-x", `${x}px`);
  cat.style.setProperty("--mouse-y", `${y}px`);
  setState(cat, "on-mouse", true);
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
    case "mouse_moved":
      return moveMouse(cat, value);
    case "click":
      cat.classList.add("on-mouse");
      return press(cat, `click-${value}`);
    case "fall_asleep":
      return setSleeping(cat, true);
    case "wake_up":
      return setSleeping(cat, false);
  }
}

function toggleStyle(cat) {
  localStorage.setItem(STYLE_KEY, isPixelStyle() ? "vector" : "pixel");
  render(cat);
}

async function start() {
  const cat = await loadCat();
  render(cat);
  stage.addEventListener("contextmenu", (event) => {
    event.preventDefault();
    toggleStyle(cat);
  });

  // Absent when the page is previewed in a plain browser.
  const tauri = window.__TAURI__;
  if (!tauri) {
    window.previewReaction = (reaction) => react(cat, reaction);
    return;
  }
  stage.addEventListener("mousedown", (event) => {
    if (event.button === 0) tauri.window.getCurrentWindow().startDragging();
  });
  await tauri.event.listen("cat", ({ payload }) => react(cat, payload));
}

start().catch((error) => console.error("miau: could not start", error));
