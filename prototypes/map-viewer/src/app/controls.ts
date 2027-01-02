import { t } from "../i18n.ts";
import type { SettingValue } from "./catalog.ts";

export interface SliderRange {
  min: number;
  max: number;
  step: number;
  unit?: string | undefined;
}

const numberFormat = new Intl.NumberFormat(document.documentElement.lang || undefined);

export function group(title: string, isOpen: boolean, rows: readonly HTMLElement[]): HTMLDetailsElement {
  const details = document.createElement("details");
  details.open = isOpen;
  const summary = document.createElement("summary");
  summary.textContent = title;
  details.append(summary, ...rows);
  return details;
}

export function button(text: string, onClick: () => void, isMain = false): HTMLButtonElement {
  const element = document.createElement("button");
  element.type = "button";
  element.textContent = text;
  element.classList.toggle("main", isMain);
  element.addEventListener("click", onClick);
  return element;
}

export function select(label: string, options: ReadonlyMap<string, string>, value: string, onChange: (value: string) => void): HTMLElement {
  const input = document.createElement("select");
  for (const [id, text] of options) input.append(new Option(text, id));
  input.value = value;
  input.addEventListener("change", () => onChange(input.value));
  return row(label, input);
}

export function checkbox(label: string, isChecked: boolean, onChange: (isChecked: boolean) => void): HTMLElement {
  const input = document.createElement("input");
  input.type = "checkbox";
  input.checked = isChecked;
  input.addEventListener("change", () => onChange(input.checked));
  return row(label, input);
}

export function color(label: string, value: string, onChange: (value: string) => void): HTMLElement {
  return row(label, colorInput(label, value, onChange));
}

export function colorList(label: string, values: readonly string[], onChange: (values: string[]) => void): HTMLElement {
  const current = [...values];
  const swatches = document.createElement("span");
  swatches.className = "swatches";
  swatches.append(
    ...current.map((value, index) =>
      colorInput(t("appView.colorNumber", { label, number: index + 1 }), value, (next) => {
        current[index] = next;
        onChange([...current]);
      }),
    ),
  );
  const container = document.createElement("div");
  container.className = "row";
  const name = document.createElement("span");
  name.textContent = label;
  container.append(name, swatches);
  return container;
}

export function slider(label: string, value: number, range: SliderRange, onChange: (value: number) => void, eventName: "input" | "change"): HTMLElement {
  const input = document.createElement("input");
  input.type = "range";
  input.min = String(range.min);
  input.max = String(range.max);
  input.step = String(range.step);
  input.value = String(value);
  const output = document.createElement("output");
  const show = (): void => {
    output.textContent = [numberFormat.format(Number(input.value)), range.unit].filter(Boolean).join(" ");
  };
  show();
  input.addEventListener("input", show);
  input.addEventListener(eventName, () => onChange(Number(input.value)));
  return row(label, input, output);
}

export function settingControl(
  label: string,
  kind: string,
  value: SettingValue | undefined,
  range: Partial<SliderRange>,
  onChange: (value: SettingValue) => void,
): HTMLElement {
  if (kind === "color") return color(label, String(value), onChange);
  if (kind === "colorList") return colorList(label, value as readonly string[], onChange);
  const { min = 0, max = 1, step = 1, unit } = range;
  return slider(label, Number(value), { min, max, step, unit }, onChange, "input");
}

function colorInput(label: string, value: string, onChange: (value: string) => void): HTMLInputElement {
  const input = document.createElement("input");
  input.type = "color";
  input.value = value;
  input.setAttribute("aria-label", label);
  input.addEventListener("input", () => onChange(input.value));
  return input;
}

function row(label: string, ...inputs: readonly HTMLElement[]): HTMLElement {
  const element = document.createElement("label");
  element.className = "row";
  const name = document.createElement("span");
  name.textContent = label;
  element.append(name, ...inputs);
  return element;
}
