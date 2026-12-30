// The clothes section of the studio: one line per slot, with the colours of the item worn.

import { colorPicker, element, note } from "./dom.js";

// Keys follow `miau_core::Slot`.
const SLOTS = [
  ["head", "Cabeça"],
  ["face", "Rosto"],
  ["neck", "Pescoço"],
  ["body", "Corpo"],
  ["keyboard", "Teclado"],
  ["mouse", "Mouse"],
];

function dyePicker(item, { key, label }, value, send) {
  return colorPicker({ name: `${item.name}: ${label}`, title: label, value }, (color) =>
    send("dye", { item: item.id, key, color }),
  );
}

function slotLine([slot, title], items, send) {
  const choices = items.filter((item) => item.slot === slot);
  const select = element("select", { id: `slot-${slot}` }, [
    element("option", { value: "", textContent: "Nada" }),
    ...choices.map((item) => element("option", { value: item.id, textContent: item.name })),
  ]);
  select.addEventListener("change", () => send("wear", { slot, item: select.value || null }));
  const dyes = element("span", { className: "row" });
  const node = element("div", { className: "row slot" }, [
    element("label", { htmlFor: select.id, textContent: title }),
    select,
    dyes,
  ]);

  // The list shows the choice of the person. The colours are those of the item seen, which a mod
  // may have put over that choice.
  function show({ outfit, pieces }) {
    const chosen = outfit.worn[slot];
    select.value = choices.some((one) => one.id === chosen) ? chosen : "";
    const piece = pieces[slot];
    const seen = choices.find((one) => one.id === piece?.id);
    if (!seen) return dyes.replaceChildren();
    const pickers = seen.colors.map((dye) => dyePicker(seen, dye, piece.colors[dye.key], send));
    if (seen.id !== chosen) pickers.unshift(element("span", { textContent: `${seen.name} (mod)` }));
    dyes.replaceChildren(...pickers);
  }

  return { node, show };
}

// `send` runs a command of the app; the change comes back to `show` as new settings.
export function createWardrobe({ items, rejected, folder }, send) {
  const lines = SLOTS.map((slot) => slotLine(slot, items, send));
  const notes = [`Para incluir itens, copie as pastas para ${folder} e reabra esta janela.`];
  notes.push(...rejected.map((reason) => `Item recusado. ${reason}`));
  return {
    nodes: [
      ...lines.map((line) => line.node),
      ...notes.map(note),
    ],
    show: (view) => lines.forEach((line) => line.show(view)),
  };
}
