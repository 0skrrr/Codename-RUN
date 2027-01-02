import { el } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { icon } from "../../shared/icons.ts";
import { Signal } from "../../shared/signal.ts";

export const TABS = ["map", "trade", "runs", "standings", "you"] as const;
export type Tab = (typeof TABS)[number];
export type PanelTab = Exclude<Tab, "map">;

export interface Shell {
  readonly tab: Signal<Tab>;
  readonly map: HTMLElement;
  readonly notices: HTMLElement;
  readonly cards: HTMLElement;
  readonly run: HTMLElement;
  readonly mapTools: HTMLElement;
  readonly summary: HTMLElement;
  showPanel(content: HTMLElement): void;
  setTabShown(tab: Tab, isShown: boolean): void;
}

export function mountShell(root: HTMLElement): Shell {
  const tab = new Signal<Tab>("map");
  const map = el("div", { id: "map", role: "region", "aria-label": t("map.label") });
  const notices = el("div", { id: "notices" });
  const summary = el("div", { id: "summary" });
  const mapTools = el("div", { id: "map-tools" });
  const cards = el("div", { id: "cards" });
  const run = el("section", { id: "run", hidden: true, "aria-label": t("runs.label") });
  const dock = el("div", { id: "dock" }, mapTools, cards, run);
  const panel = el("main", { id: "panel", tabindex: "-1", hidden: true });
  const buttons = new Map(TABS.map((name) => [name, tabButton(name, tab)]));
  const navigation = el("nav", { "aria-label": t("navigation.label") }, ...buttons.values());
  root.append(map, el("header", { id: "top" }, notices, summary), dock, panel, navigation);

  tab.subscribe((active) => {
    root.dataset.tab = active;
    panel.hidden = active === "map";
    for (const [name, button] of buttons) {
      if (name === active) button.setAttribute("aria-current", "page");
      else button.removeAttribute("aria-current");
    }
  });
  return {
    tab,
    map,
    notices,
    cards,
    run,
    mapTools,
    summary,
    showPanel(content) {
      panel.replaceChildren(content);
      panel.scrollTop = 0;
      panel.focus({ preventScroll: true });
    },
    setTabShown(name, isShown) {
      const button = buttons.get(name);
      if (button) button.hidden = !isShown;
      if (!isShown && tab.value === name) tab.set("map");
    },
  };
}

function tabButton(name: Tab, tab: Signal<Tab>): HTMLButtonElement {
  const label = el("span", {}, t(`navigation.${name}`));
  const button = el("button", { type: "button", "data-tab": name }, icon(name), label);
  button.addEventListener("click", () => tab.set(name));
  return button;
}
