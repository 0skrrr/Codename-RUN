import { call } from "../../shared/api.ts";
import { element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { pageTitle, pagedList } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";
import { playerName } from "./format.ts";
import { ENTRIES_PER_PAGE, type PlayerOverview } from "./types.ts";

const SEARCH_DELAY_MS = 250;

export function playersPage(): HTMLElement {
  const search = element("input", { type: "search", placeholder: t("admin.players.search") });
  search.setAttribute("aria-label", t("admin.players.search"));
  const list = element("div", { className: "list" });
  let timer: ReturnType<typeof setTimeout> | undefined;
  search.addEventListener("input", () => {
    clearTimeout(timer);
    timer = setTimeout(showPlayers, SEARCH_DELAY_MS);
  });
  showPlayers();
  return element(
    "div",
    {},
    pageTitle(t("admin.page.players"), t("admin.page.players.about")),
    element("div", { className: "filters" }, search),
    list,
  );

  function showPlayers(): void {
    const query = encodeURIComponent(search.value.trim());
    const players = pagedList<PlayerOverview>({
      pageSize: ENTRIES_PER_PAGE,
      emptyText: t("admin.players.noneFound"),
      load: (_, loaded) => call("GET", `admin/players?search=${query}&offset=${loaded}`),
      render: table,
    });
    list.replaceChildren(players);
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
