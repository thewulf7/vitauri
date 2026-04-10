export function View(style, ...children) {
  return { type: "view", style, children };
}

export function Text(value) {
  return { type: "text", value };
}

export function Button(label, command, payload) {
  return { type: "button", label, command, payload };
}
