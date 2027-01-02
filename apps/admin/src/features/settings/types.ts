export type Localized = Readonly<Record<string, string>>;
export type Value = boolean | number | string | null | readonly string[] | Localized;

export interface NumberLimits {
  min: number;
  max: number;
  step: number;
  unit?: string;
}

export type Kind =
  | { kind: "toggle" }
  | (NumberLimits & { kind: "integer" })
  | (NumberLimits & { kind: "number" })
  | { kind: "choice"; options: readonly string[] }
  | { kind: "color" }
  | { kind: "colorList"; minItems: number; maxItems: number }
  | { kind: "text"; minLength: number; maxLength: number }
  | { kind: "localizedText"; maxLength: number }
  | { kind: "optionalTime" };

export type KindOf<Name extends Kind["kind"]> = Extract<Kind, { kind: Name }>;
export type Setting = Kind & { key: string; default: Value };

export interface SettingGroup {
  id: string;
  isServerOnly: boolean;
  settings: readonly Setting[];
}

export type Texts = Readonly<Record<string, Readonly<Record<string, string>>>>;

export interface SettingsDocument {
  settings: Readonly<Record<string, Value>>;
  texts: Texts;
}

export interface Look {
  id: string;
  settings: Readonly<Record<string, Value>>;
}

export interface SettingsOverview {
  groups: readonly SettingGroup[];
  texts: Texts;
  looks: readonly Look[];
  revision: number;
  document: SettingsDocument;
}

export interface Revision {
  revision: number;
  document: SettingsDocument;
  adminName: string;
  note: string;
  restoredRevision: number | null;
  publishedAtMs: number;
}

export interface Change {
  key: string;
  before: Value;
  after: Value;
}
