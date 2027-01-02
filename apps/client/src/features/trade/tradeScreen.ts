import type { Shipment, Trade, TradeRoute } from "../../shared/api/types.ts";
import { actionButton, el } from "../../shared/dom.ts";
import { type Fact, factList } from "../../shared/facts.ts";
import { formatDateTime, formatNumber, language, t, tCount } from "../../shared/i18n.ts";
import type { AppConfig } from "../appConfig/types.ts";
import { formatDistance } from "../runs/format.ts";
import { destinationName } from "./routeCard.ts";

interface TradeScreenOptions {
  readonly trade: Trade | null;
  readonly config: AppConfig;
  readonly onRoute: (route: TradeRoute) => void;
  readonly onBase: (hex: string) => void;
}

export function tradeScreen({ trade, config, onRoute, onBase }: TradeScreenOptions): HTMLElement {
  const title = el("h1", {}, t("navigation.trade"));
  if (!trade) return el("div", { class: "page" }, title, el("p", {}, t("common.notLoaded")));
  const { baseHex, routes, shipments } = trade;
  return el(
    "div",
    { class: "page" },
    title,
    factList(goodsFacts(trade), "numbers"),
    baseHex
      ? actionButton(t("trade.showBase"), () => onBase(baseHex))
      : hint(t("trade.noBase", { hexes: formatNumber(config.rules.bases.requiredHexes) })),
    el("h2", {}, t("trade.routes")),
    routes.length > 0
      ? el("ul", { class: "list" }, ...routes.map((route) => routeItem(route, onRoute)))
      : hint(t("trade.noRoutes")),
    config.app.switches.showShipments && shipments.length > 0
      ? el("section", { class: "stack" }, el("h2", {}, t("trade.shipments")), shipmentList(shipments, routes))
      : null,
  );
}

function goodsFacts({ goods, goodsPerDay, storageLimit }: Trade): Fact[] {
  return [
    [t("trade.goods"), formatNumber(goods)],
    [t("trade.perDayLabel"), t("trade.more", { amount: formatNumber(goodsPerDay) })],
    [t("trade.storage"), formatNumber(storageLimit)],
  ];
}

function routeItem(route: TradeRoute, onRoute: (route: TradeRoute) => void): HTMLElement {
  const summary = t("trade.routeSummary", {
    distance: formatDistance(route.lengthMeters, language),
    free: formatNumber(route.freeCapacityToday),
  });
  const button = actionButton("", () => onRoute(route), { class: "list-button" });
  button.append(el("strong", {}, destinationName(route)), el("span", {}, summary));
  return el("li", {}, button);
}

function shipmentList(shipments: readonly Shipment[], routes: readonly TradeRoute[]): HTMLElement {
  const items = shipments.map(({ routeId, amount, arrivesAtMs }) => {
    const route = routes.find((candidate) => candidate.routeId === routeId);
    const arrival = t("trade.arrives", { time: formatDateTime(arrivesAtMs) });
    return el(
      "li",
      { class: "list-row" },
      el("strong", {}, route ? destinationName(route) : t("trade.route")),
      el("span", {}, `${tCount("trade.goodsCount", amount)} · ${arrival}`),
    );
  });
  return el("ul", { class: "list" }, ...items);
}

function hint(text: string): HTMLElement {
  return el("p", { class: "empty" }, text);
}
