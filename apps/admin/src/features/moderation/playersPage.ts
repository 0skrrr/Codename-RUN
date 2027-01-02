import { call } from "../../shared/api.ts";
import { element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { loadInto, pageTitle } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";
import { playerName } from "./format.ts";
import type { PlayerOverview } from "./types.ts";

const SEARCH_DELAY_MS = 250;

export function playersPage(): HTMLElement {
  const search = element("input", { type: "search", placeholder: t("admin.players.search") });
  search.setAttribute("aria-label", t("admin.players.search"));
  const list = element("div", { className: "list" });
  let timer: ReturnType<typeof setTimeout> | undefined;
  search.addEventListener("input", () => {
    clearTimeout(timer);
    timer = setTimeout(() => void showPlayers(), SEARCH_DELAY_MS);
  });
  void showPlayers();
  return element(
    "div",
    {},
    pageTitle(t("admin.page.players"), t("admin.page.players.about")),
    element("div", { className: "filters" }, search),
    list,
  );

  function showPlayers(): Promise<void> {
    return loadInto(list, async () => {
      const query = encodeURIComponent(search.value.trim());
      const players = await call<PlayerOverview[]>("GET", `admin/players?search=${query}`);
      if (players.length === 0) {
        return [element("p", { className: "empty" }, t("admin.players.noneFound"))];
      }
      return [table(players)];
    });
  }
}

function table(players: readonly PlayerOverview[]): HTMLElement {
  const columns = ["player", "joined", "hexes", "countedRuns", "heldRuns", "rejectedRuns", "openReports"];
  const rows = players.map((player) => {
    const link = element("a", { href: `#players/${player.playerId}` }, playerName(player.name, player.number));
    const isSuspended = player.suspendedSinceMs !== null;
    const numbers = [player.hexes, player.countedRuns, player.heldRuns, player.rejectedRuns, player.openReports];
    return element(
      "tr",
      {},
      element(
        "th",
        { scope: "row" },
        link,
        isSuspended && element("span", { className: "badge" }, t("admin.players.suspended")),
      ),
      element("td", {}, formatTime(player.createdAtMs)),
      ...numbers.map((value) => element("td", {}, String(value))),
    );
  });
  const head = columns.map((column) => element("th", { scope: "col" }, t(`admin.fact.${column}`)));
  return element(
    "div",
    { className: "table-scroll card" },
    element("table", {}, element("thead", {}, element("tr", {}, ...head)), element("tbody", {}, ...rows)),
  );
}
