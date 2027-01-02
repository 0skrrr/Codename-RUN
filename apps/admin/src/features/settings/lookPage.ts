import { button, element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { pageTitle } from "../../shared/page.ts";
import { appPreview } from "./appPreview.ts";
import type { Draft } from "./draft.ts";
import { settingCard } from "./settingRow.ts";
import type { Workspace } from "./workspace.ts";

const MODES = ["light", "dark"] as const;
type Mode = (typeof MODES)[number];

function themeKeys(draft: Draft): string[] {
  return draft.overview.groups
    .filter(({ id }) => id.startsWith("theme."))
    .flatMap((group) => group.settings.map((setting) => setting.key));
}

export function lookPage(workspace: Workspace): HTMLElement {
  let mode: Mode = "light";
  const cards = element("div", { className: "cards" });
  const preview = appPreview();
  const ready = element(
    "select",
    { attributes: { "aria-label": t("admin.look.ready") } },
    new Option(t("admin.look.ready"), ""),
    ...workspace.draft.overview.looks.map(({ id }) => new Option(t(`admin.look.ready.${id}`), id)),
  );
  ready.addEventListener("change", () => {
    const { draft } = workspace;
    const look = draft.overview.looks.find(({ id }) => id === ready.value);
    if (look) draft.applyLook(look, themeKeys(draft));
    ready.value = "";
    draw();
  });
  const tabs = MODES.map((name) => {
    const tab = button(t(`admin.look.${name}`), () => {
      mode = name;
      draw();
    });
    return { name, tab };
  });
  let shownCards: ReturnType<typeof settingCard>[] = [];
  const page = element(
    "div",
    {},
    pageTitle(t("admin.page.look"), t("admin.page.look.about"), ready),
    element(
      "div",
      { className: "look" },
      element(
        "div",
        {},
        element(
          "div",
          { className: "tabs", attributes: { role: "group", "aria-label": t("admin.look.mode") } },
          ...tabs.map(({ tab }) => tab),
        ),
        cards,
      ),
      preview.element,
    ),
  );
  const stop = workspace.onUpdate(() => (page.isConnected ? update() : stop()));
  draw();
  return page;

  function draw(): void {
    const groups = workspace.draft.overview.groups.filter(
      ({ id }) => id === "theme" || id.startsWith(`theme.${mode}.`),
    );
    shownCards = groups.map((group) => settingCard(group, workspace.draft));
    cards.replaceChildren(...shownCards.map((card) => card.element));
    for (const { name, tab } of tabs) tab.setAttribute("aria-pressed", String(name === mode));
    update();
  }

  function update(): void {
    shownCards.forEach((card) => card.update(workspace.problems));
    preview.show(workspace.draft, mode);
  }
}
