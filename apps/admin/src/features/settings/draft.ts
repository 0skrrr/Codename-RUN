import type { Change, Look, Setting, SettingsDocument, SettingsOverview, Value } from "./types.ts";

const TEXT_KEY = /^([a-z]{2}):(.+)$/;

export function textKey(language: string, key: string): string {
  return `${language}:${key}`;
}

export function splitTextKey(key: string): { language: string; key: string } | null {
  const match = TEXT_KEY.exec(key);
  return match?.[1] && match[2] ? { language: match[1], key: match[2] } : null;
}

export function isSame(first: Value | undefined, second: Value | undefined): boolean {
  return canonical(first) === canonical(second);
}

function canonical(value: Value | undefined): string {
  const isRecord = typeof value === "object" && value !== null && !Array.isArray(value);
  return JSON.stringify(isRecord ? Object.entries(value).sort() : value) ?? "";
}

export class Draft {
  readonly #settings: ReadonlyMap<string, Setting>;
  readonly #changes: Map<string, Value>;
  readonly #listeners = new Set<() => void>();
  overview: SettingsOverview;

  constructor(overview: SettingsOverview, changes: Iterable<readonly [string, Value]> = []) {
    this.overview = overview;
    this.#settings = new Map(
      overview.groups.flatMap((group) => group.settings).map((setting) => [setting.key, setting]),
    );
    this.#changes = new Map();
    for (const [key, value] of changes) {
      if (this.defaultOf(key) !== undefined) this.#remember(key, value);
    }
  }

  onChange(listener: () => void): () => void {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  }

  value(key: string): Value {
    return this.#changes.get(key) ?? (this.#changes.has(key) ? null : this.published(key));
  }

  published(key: string): Value {
    return this.#valueIn(this.overview.document, key);
  }

  defaultOf(key: string): Value | undefined {
    const text = splitTextKey(key);
    return text ? this.overview.texts[text.language]?.[text.key] : this.#settings.get(key)?.default;
  }

  isChanged(key: string): boolean {
    return this.#changes.has(key);
  }

  isDefault(key: string): boolean {
    return isSame(this.value(key), this.defaultOf(key));
  }

  set(key: string, value: Value): void {
    this.#remember(key, value);
    this.#notify();
  }

  reset(keys: readonly string[]): void {
    for (const key of keys) this.#remember(key, this.defaultOf(key) ?? null);
    this.#notify();
  }

  applyLook(look: Look, keys: readonly string[]): void {
    for (const key of keys) this.#remember(key, look.settings[key] ?? this.defaultOf(key) ?? null);
    this.#notify();
  }

  discard(): void {
    this.#changes.clear();
    this.#notify();
  }

  entries(): [string, Value][] {
    return [...this.#changes];
  }

  changes(): Change[] {
    return this.entries().map(([key, after]) => ({ key, before: this.published(key), after }));
  }

  changesBetween(older: SettingsDocument, newer: SettingsDocument): Change[] {
    const keys = new Set([...keysIn(older), ...keysIn(newer)]);
    return [...keys]
      .filter((key) => this.defaultOf(key) !== undefined)
      .map((key) => ({ key, before: this.#valueIn(older, key), after: this.#valueIn(newer, key) }))
      .filter((change) => !isSame(change.before, change.after));
  }

  document(): SettingsDocument {
    const settings: Record<string, Value> = { ...this.overview.document.settings };
    const texts: Record<string, Record<string, string>> = {};
    for (const [language, changed] of Object.entries(this.overview.document.texts)) {
      texts[language] = { ...changed };
    }
    for (const [key, value] of this.#changes) {
      const text = splitTextKey(key);
      if (text) (texts[text.language] ??= {})[text.key] = String(value);
      else settings[key] = value;
    }
    return { settings, texts };
  }

  #valueIn(document: SettingsDocument, key: string): Value {
    const text = splitTextKey(key);
    const own = text ? document.texts[text.language]?.[text.key] : document.settings[key];
    return own ?? this.defaultOf(key) ?? null;
  }

  #remember(key: string, value: Value): void {
    if (isSame(value, this.published(key))) this.#changes.delete(key);
    else this.#changes.set(key, value);
  }

  #notify(): void {
    for (const listener of this.#listeners) listener();
  }
}

function keysIn(document: SettingsDocument): string[] {
  const texts = Object.entries(document.texts).flatMap(([language, changed]) =>
    Object.keys(changed).map((key) => textKey(language, key)),
  );
  return [...Object.keys(document.settings), ...texts];
}
