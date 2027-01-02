import { fetchStandings } from "../../shared/api/commands.ts";
import type { Standing, Standings } from "../../shared/api/types.ts";
import { load } from "../../shared/connection.ts";
import { el } from "../../shared/dom.ts";
import { formatNumber, t, tCount } from "../../shared/i18n.ts";
import { playerName } from "../../shared/playerName.ts";

export async function standingsScreen(): Promise<HTMLElement> {
  const standings = await load(fetchStandings);
  return el(
    "div",
    { class: "page" },
    el("h1", {}, t("navigation.standings")),
    ...(standings ? content(standings) : [el("p", {}, t("common.notLoaded"))]),
  );
}

export function isOutsideTop({ top, me }: Standings): boolean {
  return me !== null && !top.some(({ player }) => player.playerId === me.player.playerId);
}

function content(standings: Standings): HTMLElement[] {
  const { top, me } = standings;
  if (top.length === 0) return [el("p", { class: "empty" }, t("standings.empty"))];
  const list = el("ol", { class: "standings" }, ...top.map(row));
  const mine = me && isOutsideTop(standings) ? [el("ol", { class: "standings" }, row(me))] : [];
  return [list, ...mine];
}

function row({ rank, player, hexes, strategicPoints, score }: Standing): HTMLElement {
  const details = [
    tCount("standings.hexes", hexes),
    ...(strategicPoints > 0 ? [tCount("standings.points", strategicPoints)] : []),
  ];
  const you = player.isMe ? el("span", { class: "tag" }, t("standings.you")) : null;
  return el(
    "li",
    { class: player.isMe ? "me" : null, "data-rank": String(rank) },
    el("span", { class: "rank" }, String(rank)),
    el("div", {}, el("strong", {}, playerName(player), " ", you), el("span", {}, details.join(" · "))),
    el("span", { class: "score" }, formatNumber(score)),
  );
}
