import { actionButton, el } from "../../shared/dom.ts";
import { language, languages, t } from "../../shared/i18n.ts";
import { saveAppearance, saveLanguage } from "../../shared/preferences.ts";
import { segmented } from "../../shared/segmented.ts";
import type { ThemeChoice } from "../../shared/theme/types.ts";
import { appearance } from "../appConfig/appearance.ts";
import type { AppConfig } from "../appConfig/types.ts";
import { openBatterySettings } from "../runs/commands.ts";
import { runErrorKey } from "../runs/runView.ts";
import { section } from "./section.ts";

const APPEARANCES: readonly ThemeChoice[] = ["auto", "light", "dark"];

export function appSections(config: AppConfig, isPhone: boolean): HTMLElement[] {
  const canPickAppearance = config.theme.mode === "auto";
  return [
    section(
      t("settings.title"),
      canPickAppearance ? el("h3", {}, t("settings.appearance")) : null,
      canPickAppearance ? appearancePicker() : null,
      el("h3", {}, t("settings.language")),
      languagePicker(),
    ),
    ...(isPhone ? [batterySection()] : []),
  ];
}

function appearancePicker(): HTMLElement {
  return segmented(
    "appearance",
    t("settings.appearance"),
    APPEARANCES.map((value) => ({ value, label: t(`settings.appearance.${value}`) })),
    appearance.value,
    (value) => {
      saveAppearance(value);
      appearance.set(value);
    },
  );
}

function languagePicker(): HTMLElement {
  return segmented(
    "language",
    t("settings.language"),
    languages.map((value) => ({ value, label: languageName(value) })),
    language,
    (value) => {
      saveLanguage(value);
      location.reload();
    },
  );
}

function languageName(code: string): string {
  return new Intl.DisplayNames(code, { type: "language" }).of(code) ?? code;
}

function batterySection(): HTMLElement {
  const message = el("p", { class: "problem", role: "alert" });
  const open = actionButton(t("runs.battery.open"), () => {
    void openBatterySettings().catch((error) => (message.textContent = t(runErrorKey(error))));
  });
  return section(t("runs.battery.title"), el("p", {}, t("runs.battery.text")), open, message);
}
