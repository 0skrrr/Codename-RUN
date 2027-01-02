import { button, element } from "../../shared/dom.ts";
import { language as uiLanguage, t } from "../../shared/i18n.ts";
import { fromLocalInput, toLocalInput } from "../../shared/time.ts";
import { optionLabel, settingLabel } from "./labels.ts";
import type { KindOf, Localized, NumberLimits, Setting, Value } from "./types.ts";

type Save = (value: Value) => void;

const HEX_COLOR = /^#[0-9a-f]{6}$/i;
const NEW_COLOR = "#888888";
const TEXT_ROWS = 2;
const languageNames = new Intl.DisplayNames(uiLanguage, { type: "language" });

export function languageName(code: string): string {
  return languageNames.of(code) ?? code;
}

export function control(setting: Setting, value: Value, save: Save): HTMLElement {
  const label = settingLabel(setting.key);
  switch (setting.kind) {
    case "toggle":
      return toggle(label, value === true, save);
    case "integer":
    case "number":
      return numberInput(label, setting, Number(value), save);
    case "choice":
      return choice(label, setting, String(value), save);
    case "color":
      return colorInput(label, String(value), save);
    case "colorList":
      return colorList(label, setting, value as readonly string[], save);
    case "text":
      return textInput(label, String(value), setting.maxLength, save);
    case "localizedText":
      return localizedText(label, value as Localized, setting.maxLength, save);
    case "optionalTime":
      return timeInput(label, value as number | null, save);
  }
}

function toggle(label: string, isOn: boolean, save: Save): HTMLElement {
  const input = element("input", { type: "checkbox", checked: isOn, className: "switch" });
  input.setAttribute("role", "switch");
  input.setAttribute("aria-label", label);
  input.addEventListener("change", () => save(input.checked));
  return input;
}

function numberInput(
  label: string,
  limits: NumberLimits,
  value: number,
  save: Save,
): HTMLElement {
  const shared = { min: String(limits.min), max: String(limits.max), step: String(limits.step) };
  const slider = element("input", { type: "range", ...shared, value: String(value) });
  const exact = element("input", { type: "number", ...shared, value: String(value) });
  slider.setAttribute("aria-label", label);
  exact.setAttribute("aria-label", t("admin.control.exact", { label }));
  slider.addEventListener("input", () => {
    exact.value = slider.value;
    save(slider.valueAsNumber);
  });
  exact.addEventListener("input", () => {
    if (Number.isNaN(exact.valueAsNumber)) return;
    slider.value = exact.value;
    save(exact.valueAsNumber);
  });
  const unit = element("span", { className: "unit" }, limits.unit ?? "");
  return element("div", { className: "number-control" }, slider, exact, unit);
}

function choice(
  label: string,
  setting: KindOf<"choice"> & { key: string },
  value: string,
  save: Save,
): HTMLElement {
  const select = element("select", { attributes: { "aria-label": label } });
  for (const option of setting.options) {
    const isSelected = option === value;
    select.append(new Option(optionLabel(setting.key, option), option, isSelected, isSelected));
  }
  select.addEventListener("change", () => save(select.value));
  return select;
}

function colorInput(label: string, value: string, save: Save): HTMLElement {
  const picker = element("input", { type: "color", value });
  const hex = element("input", { type: "text", value, maxLength: 7, spellcheck: false });
  picker.setAttribute("aria-label", label);
  hex.setAttribute("aria-label", t("admin.control.hex", { label }));
  picker.addEventListener("input", () => {
    hex.value = picker.value;
    save(picker.value);
  });
  hex.addEventListener("input", () => {
    if (!HEX_COLOR.test(hex.value)) return;
    picker.value = hex.value;
    save(hex.value.toLowerCase());
  });
  return element("div", { className: "color-control" }, picker, hex);
}

function colorList(
  label: string,
  limits: KindOf<"colorList">,
  value: readonly string[],
  save: Save,
): HTMLElement {
  const list = element("div", { className: "color-list", attributes: { role: "group" } });
  list.setAttribute("aria-label", label);
  let colors = [...value];
  const change = (next: string[]): void => {
    colors = next;
    save(colors);
    draw();
  };
  const draw = (): void => {
    list.replaceChildren(...colors.map(colorAt));
    if (colors.length < limits.maxItems) {
      list.append(button(t("admin.control.addColor"), () => change([...colors, NEW_COLOR])));
    }
    if (colors.length > limits.minItems) {
      list.append(button(t("admin.control.removeColor"), () => change(colors.slice(0, -1))));
    }
  };
  const colorAt = (color: string, index: number): HTMLElement => {
    const picker = element("input", { type: "color", value: color });
    picker.setAttribute("aria-label", t("admin.control.colorNumber", { number: String(index + 1) }));
    picker.addEventListener("input", () => {
      colors = colors.with(index, picker.value);
      save(colors);
    });
    return picker;
  };
  draw();
  return list;
}

function textInput(label: string, value: string, maxLength: number, save: Save): HTMLElement {
  const input = element("input", { type: "text", value, maxLength });
  input.setAttribute("aria-label", label);
  input.addEventListener("input", () => save(input.value));
  return input;
}

function localizedText(
  label: string,
  value: Localized,
  maxLength: number,
  save: Save,
): HTMLElement {
  let texts = { ...value };
  const inputs = Object.entries(value).map(([code, text]) => {
    const input = element("textarea", { value: text, maxLength, rows: TEXT_ROWS, lang: code });
    input.setAttribute("aria-label", t("admin.control.inLanguage", { label, language: languageName(code) }));
    input.addEventListener("input", () => {
      texts = { ...texts, [code]: input.value.replaceAll("\n", " ") };
      save(texts);
    });
    return element("div", {}, element("small", {}, languageName(code)), input);
  });
  return element("div", { className: "localized-control" }, ...inputs);
}

function timeInput(label: string, value: number | null, save: Save): HTMLElement {
  const input = element("input", { type: "datetime-local" });
  input.value = value === null ? "" : toLocalInput(value);
  input.setAttribute("aria-label", label);
  input.addEventListener("input", () => save(fromLocalInput(input.value)));
  return input;
}
