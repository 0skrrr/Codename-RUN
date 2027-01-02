import { el } from "./dom.ts";

export interface Choice<Value extends string> {
  readonly value: Value;
  readonly label: string;
}

export function segmented<Value extends string>(
  name: string,
  legend: string,
  choices: readonly Choice<Value>[],
  selected: Value,
  onChange: (value: Value) => void,
): HTMLFieldSetElement {
  const options = choices.map(({ value, label }) => {
    const input = el("input", { type: "radio", name, value, checked: value === selected });
    input.addEventListener("change", () => onChange(value));
    return el("label", {}, input, el("span", {}, label));
  });
  const caption = el("legend", { class: "visually-hidden" }, legend);
  return el("fieldset", { class: "segmented" }, caption, ...options);
}
