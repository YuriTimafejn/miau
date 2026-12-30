// The mods section of the studio: one line per installed mod, each with its switch.

import { element, note } from "./dom.js";

function modLine({ id, name, author, description, enabled, problem }, toggle) {
  const box = element("input", { type: "checkbox", checked: enabled });
  box.addEventListener("change", () => toggle(id, box.checked));
  const title = author ? `${name} (${author})` : name;
  const notes = [description, problem && `Desligado. ${problem}`].filter(Boolean);
  return element("div", { className: "mod" }, [
    element("label", { className: "row" }, [box, title]),
    ...notes.map(note),
  ]);
}

export function createModList({ mods, rejected, folder }, { toggle, install }) {
  const button = element("button", { type: "button", className: "coat", textContent: "Instalar mod…" });
  button.addEventListener("click", install);
  const notes = [`Um mod instalado entra desligado. Ele também pode ser copiado para ${folder}.`];
  notes.push(...rejected.map((reason) => `Mod recusado. ${reason}`));
  return [
    ...mods.map((one) => modLine(one, toggle)),
    element("div", { className: "row" }, [button]),
    ...notes.map(note),
  ];
}
