// The mods section of the studio: one line per installed mod, each with its switch.

import { element, note } from "./dom.js";
import { local, t } from "./i18n.js";

function modLine({ id, name, author, description, enabled, problem }, toggle) {
  const box = element("input", { type: "checkbox", checked: enabled });
  box.addEventListener("change", () => toggle(id, box.checked));
  const title = author ? `${local(name)} (${author})` : local(name);
  const notes = [local(description), problem && t("mods.off", problem)].filter(Boolean);
  return element("div", { className: "mod" }, [
    element("label", { className: "row" }, [box, title]),
    ...notes.map(note),
  ]);
}

export function createModList({ mods, rejected, folder }, { toggle, install }) {
  const button = element("button", { type: "button", className: "coat", textContent: t("mods.install") });
  button.addEventListener("click", install);
  const notes = [t("mods.installed_off", folder)];
  notes.push(...rejected.map((reason) => t("mods.rejected", reason)));
  return [
    ...mods.map((one) => modLine(one, toggle)),
    element("div", { className: "row" }, [button]),
    ...notes.map(note),
  ];
}
