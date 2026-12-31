// The clothes section of the studio: one line per slot, with the colours of the item worn.

import { colorPicker, element, note } from "./dom.js";
import { local, t } from "./i18n.js";

// Keys follow `miau_core::Slot`.
const SLOTS = [
  ["head", "slot.head"],
  ["face", "slot.face"],
  ["neck", "slot.neck"],
  ["body", "slot.body"],
  ["keyboard", "slot.keyboard"],
  ["mouse", "slot.mouse"],
];

function dyePicker(item, { key, label }, value, send) {
  const title = local(label);
  return colorPicker({ name: `${local(item.name)}: ${title}`, title, value }, (color) =>
    send("dye", { item: item.id, key, color }),
  );
}

function slotLine([slot, title], items, send) {
  const choices = items.filter((item) => item.slot === slot);
  const select = element("select", { id: `slot-${slot}` }, [
    element("option", { value: "", textContent: t("wardrobe.nothing") }),
    ...choices.map((item) => element("option", { value: item.id, textContent: local(item.name) })),
  ]);
  select.addEventListener("change", () => send("wear", { slot, item: select.value || null }));
  const dyes = element("span", { className: "row" });
  const node = element("div", { className: "row slot" }, [
    element("label", { htmlFor: select.id, textContent: t(title) }),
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
    if (seen.id !== chosen) pickers.unshift(element("span", { textContent: `${local(seen.name)} (mod)` }));
    dyes.replaceChildren(...pickers);
  }

  return { node, show };
}

// `send` runs a command of the app; the change comes back to `show` as new settings.
export function createWardrobe({ items, rejected, folder }, send) {
  const lines = SLOTS.map((slot) => slotLine(slot, items, send));
  const notes = [t("wardrobe.add_items", folder)];
  notes.push(...rejected.map((reason) => t("wardrobe.rejected", reason)));
  return {
    nodes: [
      ...lines.map((line) => line.node),
      ...notes.map(note),
    ],
    show: (view) => lines.forEach((line) => line.show(view)),
  };
}
