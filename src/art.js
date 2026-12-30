// The cat drawing: loading it and painting it. Used by the cat and by the studio window.

const PAINTED_PARTS = { ears: "ears", body: "body", tail: "tail_tip", paws: "paws" };

export async function loadCat(container) {
  const response = await fetch("art/cat.svg");
  if (!response.ok) throw new Error(`cat art not found: ${response.status}`);
  container.innerHTML = await response.text();
  return container.querySelector("svg");
}

function setColors(node, prefix, colors) {
  for (const [name, color] of Object.entries(colors)) {
    node.style.setProperty(`--${prefix}${name}`, color);
  }
}

// `colors` maps a CSS variable name to a colour; `look` holds the pattern of each part.
export function paint(cat, { pet, look, colors }) {
  cat.setAttribute("data-pet", pet ?? "cat");
  setColors(cat, "", colors);
  for (const [name, part] of Object.entries(PAINTED_PARTS)) {
    cat.setAttribute(`data-${name}`, look[part].pattern);
  }
}

// `pieces` maps a slot to the drawings of the item worn there. The core made them safe.
export function dress(cat, { pieces, breed_art: breed }) {
  // A breed covers the face, ears and tail of the mutt.
  cat.toggleAttribute("data-breed", Boolean(breed));
  for (const anchor of cat.querySelectorAll(".breed-part")) {
    anchor.innerHTML = breed?.[anchor.dataset.part] ?? "";
  }
  for (const anchor of cat.querySelectorAll(".wear")) {
    const piece = pieces[anchor.dataset.slot];
    anchor.innerHTML = piece?.[anchor.dataset.pose] ?? "";
    anchor.removeAttribute("style");
    setColors(anchor, "dye-", piece?.colors ?? {});
  }
}
