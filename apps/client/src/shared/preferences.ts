import type { ThemeChoice } from "./theme/types.ts";

const LANGUAGE_KEY = "language";
const APPEARANCE_KEY = "appearance";

export function savedLanguage(): string | null {
  return localStorage.getItem(LANGUAGE_KEY);
}

export function saveLanguage(language: string): void {
  localStorage.setItem(LANGUAGE_KEY, language);
}

export function savedAppearance(): ThemeChoice {
  const saved = localStorage.getItem(APPEARANCE_KEY);
  return saved === "light" || saved === "dark" ? saved : "auto";
}

export function saveAppearance(choice: ThemeChoice): void {
  localStorage.setItem(APPEARANCE_KEY, choice);
}
