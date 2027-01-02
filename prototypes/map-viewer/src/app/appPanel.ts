import type { ThemeMode } from "../../../../apps/client/src/shared/theme/types.ts";
import { t } from "../i18n.ts";
import type { AppState } from "./appState.ts";
import { LOOK_IDS, lookValues, settingKey, THEME_GROUPS, THEME_MODES } from "./catalog.ts";
import { button, checkbox, group, select, settingControl, slider } from "./controls.ts";
import { TOWN_SETTINGS } from "./townSettings.ts";

export interface AppPanelHandlers {
  onChange(change: Partial<AppState>): void;
  onReset(): void;
  onCopy(): void;
}

const MODE_PLACEHOLDER = ".{mode}";
const FIRST_OPEN_GROUP = "theme.{mode}.map.ground";

export class AppPanel {
  readonly #groups = document.createElement("div");
  readonly #status = document.createElement("p");
  readonly #handlers: AppPanelHandlers;

  constructor(container: HTMLElement, handlers: AppPanelHandlers) {
    this.#handlers = handlers;
    this.#status.setAttribute("role", "status");
    const title = document.createElement("h1");
    title.textContent = t("appView.title");
    const lab = document.createElement("a");
    lab.href = "/";
    lab.textContent = t("appView.openLab");
    container.append(title, lab, this.#status, this.#groups);
  }

  showStatus(text: string): void {
    this.#status.textContent = text;
  }

  render(state: AppState): void {
    const open = new Map([...this.#groups.querySelectorAll("details")].map((item, index) => [index, item.open]));
    const sections = [
      ...THEME_GROUPS.map((themeGroup) => this.#themeGroup(themeGroup, state)),
      group(t("appView.town"), false, this.#townControls(state)),
    ];
    sections.forEach((section, index) => {
      section.open = open.get(index) ?? section.open;
    });
    this.#groups.replaceChildren(...this.#generalControls(state), ...sections, this.#actions());
  }

  #generalControls(state: AppState): HTMLElement[] {
    const { onChange } = this.#handlers;
    const modes = new Map(THEME_MODES.map((mode) => [mode as string, t(`admin.look.${mode}`)]));
    const looks = new Map(LOOK_IDS.map((id) => [id, t(`admin.look.ready.${id}`)]));
    return [
      select(t("admin.look.mode"), modes, state.mode, (mode) => onChange({ mode: mode as ThemeMode })),
      select(t("admin.look.ready"), looks, state.look, (look) => onChange({ look, theme: lookValues(look) })),
      checkbox(t("appView.phoneSize"), state.isPhoneSized, (isPhoneSized) => onChange({ isPhoneSized })),
    ];
  }

  #themeGroup(themeGroup: (typeof THEME_GROUPS)[number], state: AppState): HTMLDetailsElement {
    const plainId = themeGroup.id.replace(MODE_PLACEHOLDER, "");
    const rows = themeGroup.settings.map((setting) => {
      const key = settingKey(themeGroup, setting, state.mode);
      const label = t(`admin.setting.${plainId}.${setting.name}`);
      return settingControl(label, setting.kind, state.theme[key], setting, (value) => {
        this.#handlers.onChange({ theme: { [key]: value } });
      });
    });
    return group(t(`admin.group.${plainId}`), themeGroup.id === FIRST_OPEN_GROUP, rows);
  }

  #townControls(state: AppState): HTMLElement[] {
    return TOWN_SETTINGS.map((setting) =>
      slider(
        t(setting.labelKey),
        state.town[setting.key] ?? setting.default,
        setting,
        (value) => this.#handlers.onChange({ town: { [setting.key]: value } }),
        "change",
      ),
    );
  }

  #actions(): HTMLElement {
    const row = document.createElement("div");
    row.className = "actions";
    row.append(
      button(t("appView.copyChanges"), this.#handlers.onCopy, true),
      button(t("appView.reset"), this.#handlers.onReset),
    );
    return row;
  }
}
