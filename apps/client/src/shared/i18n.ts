import cs from "../../../../locales/cs.json" with { type: "json" };
import en from "../../../../locales/en.json" with { type: "json" };
import { pickLanguage, translate, type Messages, type Values } from "./translate.ts";

const FALLBACK_LANGUAGE = "en";
const messagesByLanguage: Readonly<Record<string, Messages>> = { en, cs };

export const language = pickLanguage(
  navigator.languages,
  Object.keys(messagesByLanguage),
  FALLBACK_LANGUAGE,
);

export function t(key: string, values?: Values): string {
  return translate(messagesByLanguage[language] ?? en, key, values);
}
