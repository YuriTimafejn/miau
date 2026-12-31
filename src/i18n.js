// The texts of the windows. The same files are read by the app, in Rust.

let texts = {};
// Unset until the texts are read.
let locale;

// Keys follow `miau_core::Language`.
export async function loadTexts(language) {
  const response = await fetch(`i18n/${language}.json`);
  if (!response.ok) throw new Error(`no texts for ${language}: ${response.status}`);
  texts = await response.json();
  locale = language;
}

export function currentLanguage() {
  return locale;
}

// The text under `key`, with each argument where its `{0}`, `{1}`… is.
export function t(key, ...args) {
  // Without the text, what it was about must not be lost.
  if (!(key in texts)) return [key, ...args].join(" ");
  return texts[key].replace(/\{(\d+)\}/g, (mark, index) => args[index] ?? mark);
}

// A text of an item, a breed or a mod: one for every language, or one by language.
export function local(text) {
  if (typeof text !== "object" || text === null) return text ?? "";
  return text[locale] ?? text.en ?? Object.values(text)[0] ?? "";
}

// Translates what is written in the page itself.
export function translatePage(page = document) {
  page.documentElement.lang = locale;
  for (const node of page.querySelectorAll("[data-i18n]")) node.textContent = t(node.dataset.i18n);
}
