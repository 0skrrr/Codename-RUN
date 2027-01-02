import { element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { pageTitle } from "../../shared/page.ts";
import { settingCard } from "./settingRow.ts";
import type { Workspace } from "./workspace.ts";

export function settingsPage(workspace: Workspace, section: "app" | "rules"): HTMLElement {
  const groups = workspace.draft.overview.groups.filter((group) => group.id.startsWith(`${section}.`));
  const cards = groups.map((group) => settingCard(group, workspace.draft));
  const page = element(
    "div",
    {},
    pageTitle(t(`admin.page.${section}`), t(`admin.page.${section}.about`)),
    groups.length === 0 && element("p", { className: "empty" }, t("admin.settings.empty")),
    element("div", { className: "cards" }, ...cards.map((card) => card.element)),
  );
  const update = (): void => cards.forEach((card) => card.update(workspace.problems));
  const stop = workspace.onUpdate(() => (page.isConnected ? update() : stop()));
  update();
  return page;
}
