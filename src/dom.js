// Small helper to build the studio controls.

export function element(tag, properties = {}, children = []) {
  const node = Object.assign(document.createElement(tag), properties);
  node.append(...children);
  return node;
}

// `name` is read by screen readers; `title` is the tooltip.
export function colorPicker({ name, title, value = "#000000" }, choose) {
  const picker = element("input", { type: "color", title, value });
  picker.setAttribute("aria-label", name);
  picker.addEventListener("change", () => choose(picker.value));
  return picker;
}
