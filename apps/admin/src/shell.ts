import { call } from "./shared/api.ts";
import { button, element, replaceChildren } from "./shared/dom.ts";
import { t } from "./shared/i18n.ts";
import { orNotice } from "./shared/notice.ts";
import { loadInto } from "./shared/page.ts";
import { adminsPage } from "./features/admins/adminsPage.ts";
import type { AdminProfile } from "./features/admins/types.ts";
import { logPage } from "./features/log/logPage.ts";
import { playerPage } from "./features/moderation/playerPage.ts";
import { playersPage } from "./features/moderation/playersPage.ts";
import { pointsPage } from "./features/moderation/pointsPage.ts";
import { reportsPage } from "./features/moderation/reportsPage.ts";
import { runsPage } from "./features/moderation/runsPage.ts";
import { historyPage } from "./features/settings/historyPage.ts";
import { lookPage } from "./features/settings/lookPage.ts";
import { publishBar } from "./features/settings/publishBar.ts";
import { settingsPage } from "./features/settings/settingsPage.ts";
import { textsPage } from "./features/settings/textsPage.ts";
import { Workspace } from "./features/settings/workspace.ts";

type PageName = "look" | "app" | "texts" | "rules" | "points" | "runs" | "players" | "reports" | "history" | "admins" | "log";

const NAVIGATION: readonly { id: string; pages: readonly PageName[] }[] = [
  { id: "app", pages: ["look", "app", "texts"] },
  { id: "game", pages: ["rules", "points"] },
  { id: "moderation", pages: ["runs", "reports", "players"] },
  { id: "panel", pages: ["history", "admins", "log"] },
];
const FIRST_PAGE: PageName = "look";

let stopListening = new AbortController();

export function openShell(panel: HTMLElement, admin: AdminProfile, onSignedOut: () => void): Promise<void> {
  stopListening.abort();
  stopListening = new AbortController();
  return loadInto(panel, async () => {
    const workspace = await Workspace.open();
    const content = element("main", { id: "content", tabIndex: -1 });
    const links = new Map<PageName, HTMLAnchorElement>();
    const draw = (): void => {
      const [name, detail] = currentPage(links);
      for (const [page, link] of links) {
        if (page === name) link.setAttribute("aria-current", "page");
        else link.removeAttribute("aria-current");
      }
      replaceChildren(content, pageContent(name, detail));
    };
    const pageContent = (name: PageName, detail: string): HTMLElement => {
      const pages: Readonly<Record<PageName, () => HTMLElement>> = {
        look: () => lookPage(workspace),
        app: () => settingsPage(workspace, "app"),
        texts: () => textsPage(workspace),
        rules: () => settingsPage(workspace, "rules"),
        points: pointsPage,
        runs: runsPage,
        reports: reportsPage,
        players: () => (detail ? playerPage(detail) : playersPage()),
        history: () => historyPage(workspace, draw),
        admins: () => adminsPage(admin),
        log: logPage,
      };
      return pages[name]();
    };
    const navigation = sideNavigation(links, admin, onSignedOut);
    window.addEventListener(
      "hashchange",
      () => {
        draw();
        content.focus();
        scrollTo(0, 0);
      },
      { signal: stopListening.signal },
    );
    draw();
    return [
      element(
        "div",
        { className: "shell" },
        navigation,
        element("div", { className: "workspace" }, content, publishBar(workspace, draw)),
      ),
    ];
  });
}

function currentPage(links: ReadonlyMap<PageName, unknown>): [PageName, string] {
  const [name = "", detail = ""] = location.hash.slice(1).split("/");
  return links.has(name as PageName) ? [name as PageName, detail] : [FIRST_PAGE, ""];
}

function sideNavigation(
  links: Map<PageName, HTMLAnchorElement>,
  admin: AdminProfile,
  onSignedOut: () => void,
): HTMLElement {
  const groups = NAVIGATION.map(({ id, pages }) => {
    const items = pages.map((page) => {
      const link = element("a", { href: `#${page}` }, t(`admin.page.${page}`));
      links.set(page, link);
      return element("li", {}, link);
    });
    return element("div", {}, element("h2", {}, t(`admin.navigation.${id}`)), element("ul", {}, ...items));
  });
  const signOut = button(t("admin.signOut"), () =>
    orNotice(async () => {
      await call("DELETE", "admin/session");
      onSignedOut();
    }),
  );
  return element(
    "nav",
    { attributes: { "aria-label": t("admin.navigation.title") } },
    element("strong", {}, t("admin.title")),
    ...groups,
    element("footer", {}, element("span", {}, admin.name), signOut),
  );
}
