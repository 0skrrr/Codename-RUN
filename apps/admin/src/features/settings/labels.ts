import { language, t } from "../../shared/i18n.ts";
import type { Problem } from "../../shared/api.ts";
import { splitTextKey } from "./draft.ts";
import type { Value } from "./types.ts";

const MODE_IN_KEY = /^theme\.(light|dark)\./;
const number = new Intl.NumberFormat(language, { maximumFractionDigits: 4 });
const dateAndTime = new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" });
const TIME_KEY_ENDING = "Ms";

export function withoutMode(key: string): string {
  return key.replace(MODE_IN_KEY, "theme.");
}

export function settingLabel(key: string): string {
  return t(`admin.setting.${withoutMode(key)}`);
}

export function groupLabel(id: string): string {
  return t(`admin.group.${withoutMode(id)}`);
}

export function optionLabel(key: string, option: string): string {
  return t(`admin.option.${withoutMode(key)}.${option}`);
}

export function fullLabel(key: string): string {
  const text = splitTextKey(key);
  if (text) return t("admin.change.text", { language: text.language.toUpperCase(), key: text.key });
  const mode = MODE_IN_KEY.exec(key)?.[1];
  const group = groupLabel(key.slice(0, key.lastIndexOf(".")));
  const label = t("admin.change.setting", { group, setting: settingLabel(key) });
  return mode ? t("admin.change.inMode", { label, mode: t(`admin.look.${mode}`) }) : label;
}

export function valueText(key: string, value: Value): string {
  if (typeof value === "boolean") return t(value ? "admin.value.on" : "admin.value.off");
  if (typeof value === "number") {
    return key.endsWith(TIME_KEY_ENDING) ? dateAndTime.format(value) : number.format(value);
  }
  if (value === null || value === "") return t("admin.value.none");
  if (typeof value === "string") {
    const option = optionLabel(key, value);
    return option.startsWith("admin.option.") ? value : option;
  }
  if (Array.isArray(value)) return value.join(", ");
  const texts = Object.entries(value as Record<string, string>).filter(([, text]) => text !== "");
  if (texts.length === 0) return t("admin.value.none");
  return texts.map(([name, text]) => `${name.toUpperCase()}: ${text}`).join(" · ");
}

export function problemText(problem: Problem): string {
  const other = problem.otherKey ? settingLabel(problem.otherKey) : "";
  return t(`admin.problem.${problem.code}`, { other });
}
