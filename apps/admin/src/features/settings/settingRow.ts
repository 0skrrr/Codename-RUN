import type { Problem } from "../../shared/api.ts";
import { button, element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { control } from "./controls.ts";
import type { Draft } from "./draft.ts";
import { groupLabel, problemText, settingLabel } from "./labels.ts";
import type { Setting, SettingGroup } from "./types.ts";

export interface SettingRow {
  element: HTMLElement;
  update: (problems: readonly Problem[]) => void;
}

export interface SettingCard extends SettingRow {
  settings: readonly Setting[];
}

export function settingCard(group: SettingGroup, draft: Draft): SettingCard {
  const rows = group.settings.map((setting) => settingRow(setting, draft));
  const card = element(
    "section",
    { className: "card" },
    element("h2", {}, groupLabel(group.id)),
    group.isServerOnly && element("p", { className: "hint" }, t("admin.settings.serverOnly")),
    ...rows.map((row) => row.element),
  );
  return {
    element: card,
    settings: group.settings,
    update: (problems) => rows.forEach((row) => row.update(problems)),
  };
}

function settingRow(setting: Setting, draft: Draft): SettingRow {
  const slot = element("div", { className: "control" });
  const problemLine = element("p", { className: "problem", attributes: { role: "alert" } });
  const reset = button(t("admin.settings.useDefault"), useDefault, { className: "quiet" });
  const draw = (): void =>
    slot.replaceChildren(
      control(setting, draft.value(setting.key), (value) => draft.set(setting.key, value)),
    );
  const row = element(
    "div",
    { className: `setting ${setting.kind}` },
    element("span", { className: "label" }, settingLabel(setting.key)),
    slot,
    reset,
    problemLine,
  );
  draw();

  function useDefault(): void {
    draft.reset([setting.key]);
    draw();
  }

  return {
    element: row,
    update: (problems) => {
      const own = problems.filter((problem) => problem.key === setting.key);
      problemLine.textContent = own.map(problemText).join(" ");
      reset.hidden = draft.isDefault(setting.key);
      row.classList.toggle("changed", draft.isChanged(setting.key));
    },
  };
}
