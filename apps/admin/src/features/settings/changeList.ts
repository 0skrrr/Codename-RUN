import { element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { fullLabel, valueText } from "./labels.ts";
import type { Change, Value } from "./types.ts";

const HEX_COLOR = /^#[0-9a-f]{6}$/i;

export function changeList(changes: readonly Change[]): HTMLElement {
  if (changes.length === 0) {
    return element("p", { className: "empty" }, t("admin.change.nothing"));
  }
  const rows = changes.map((change) =>
    element(
      "tr",
      {},
      element("th", { scope: "row" }, fullLabel(change.key)),
      element("td", {}, ...shownValue(change.key, change.before)),
      element("td", {}, ...shownValue(change.key, change.after)),
    ),
  );
  const head = element(
    "tr",
    {},
    ...["what", "before", "after"].map((column) =>
      element("th", { scope: "col" }, t(`admin.change.${column}`)),
    ),
  );
  return element(
    "div",
    { className: "table-scroll" },
    element("table", { className: "changes" }, element("thead", {}, head), element("tbody", {}, ...rows)),
  );
}

function shownValue(key: string, value: Value): (HTMLElement | string)[] {
  const colors = (Array.isArray(value) ? value : [value]).filter(isColor);
  return [...colors.map(swatch), valueText(key, value)];
}

function isColor(value: unknown): value is string {
  return typeof value === "string" && HEX_COLOR.test(value);
}

function swatch(color: string): HTMLElement {
  const created = element("span", { className: "swatch" });
  created.style.background = color;
  return created;
}
