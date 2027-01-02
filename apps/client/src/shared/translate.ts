export type Messages = Readonly<Record<string, string>>;
export type Values = Readonly<Record<string, string>>;

export function pickLanguage(
  preferred: readonly string[],
  available: readonly string[],
  fallback: string,
): string {
  for (const tag of preferred) {
    const base = tag.toLowerCase().split("-")[0] ?? "";
    if (available.includes(base)) return base;
  }
  return fallback;
}

export function translate(messages: Messages, key: string, values: Values = {}): string {
  const template = messages[key] ?? key;
  return template.replace(/\{(\w+)\}/g, (match: string, name: string) => values[name] ?? match);
}

export function pluralKey(key: string, count: number, language: string): string {
  return `${key}.${new Intl.PluralRules(language).select(count)}`;
}
