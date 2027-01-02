import cs from "../../../../locales/cs.json" with { type: "json" };
import en from "../../../../locales/en.json" with { type: "json" };
import { savedLanguage } from "./preferences.ts";
import { pickLanguage, pluralKey, translate, type Messages, type Values } from "./translate.ts";

const FALLBACK_LANGUAGE = "en";
const messagesByLanguage: Readonly<Record<string, Messages>> = { en, cs };
let changedTexts: Messages = {};

export const languages = Object.keys(messagesByLanguage);
export const language = pickLanguage(
  [savedLanguage() ?? "", ...navigator.languages],
  languages,
  FALLBACK_LANGUAGE,
);

export function useChangedTexts(texts: Readonly<Record<string, Messages>>): void {
  changedTexts = texts[language] ?? {};
}

export function t(key: string, values?: Values): string {
  const original = messagesByLanguage[language] ?? en;
  return translate(key in changedTexts ? changedTexts : original, key, values);
}

export function tCount(key: string, count: number): string {
  return t(pluralKey(key, count, language), { count: formatNumber(count) });
}

export function localized(texts: Readonly<Record<string, string>>): string {
  return texts[language] || texts[FALLBACK_LANGUAGE] || "";
}

export function formatNumber(value: number): string {
  return new Intl.NumberFormat(language).format(value);
}

export function formatDate(atMs: number): string {
  return new Intl.DateTimeFormat(language, { dateStyle: "medium" }).format(atMs);
}

export function formatDateTime(atMs: number): string {
  return new Intl.DateTimeFormat(language, { dateStyle: "medium", timeStyle: "short" }).format(atMs);
}
