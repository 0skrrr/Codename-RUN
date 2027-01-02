import type { ModeTheme, ThemeMode } from "../../../../client/src/shared/theme/types.ts";
import type { Draft } from "./draft.ts";

interface Branch {
  [name: string]: unknown;
}

export function previewTheme(draft: Draft, mode: ThemeMode): ModeTheme {
  const prefix = `theme.${mode}.`;
  const theme: Branch = {};
  for (const group of draft.overview.groups) {
    for (const { key } of group.settings) {
      if (key.startsWith(prefix)) place(theme, key.slice(prefix.length).split("."), draft.value(key));
    }
  }
  return theme as unknown as ModeTheme;
}

function place(branch: Branch, [name = "", ...rest]: readonly string[], value: unknown): void {
  if (rest.length === 0) branch[name] = value;
  else place((branch[name] ??= {}) as Branch, rest, value);
}
