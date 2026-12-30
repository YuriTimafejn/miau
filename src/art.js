// The cat drawing: loading it and painting it. Used by the cat and by the studio window.

const PAINTED_PARTS = { ears: "ears", body: "body", tail: "tail_tip", paws: "paws" };

export async function loadCat(container) {
  const response = await fetch("art/cat.svg");
  if (!response.ok) throw new Error(`cat art not found: ${response.status}`);
  container.innerHTML = await response.text();
  return container.querySelector("svg");
}

// `colors` maps a CSS variable name to a colour; `look` holds the pattern of each part.
export function paint(cat, { look, colors }) {
  for (const [name, color] of Object.entries(colors)) cat.style.setProperty(`--${name}`, color);
  for (const [name, part] of Object.entries(PAINTED_PARTS)) {
    cat.setAttribute(`data-${name}`, look[part].pattern);
  }
}
