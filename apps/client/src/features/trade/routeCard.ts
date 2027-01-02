import { sendShipment } from "../../shared/api/commands.ts";
import type { Trade, TradeRoute } from "../../shared/api/types.ts";
import { attempt } from "../../shared/connection.ts";
import { el } from "../../shared/dom.ts";
import { factList } from "../../shared/facts.ts";
import { formatNumber, language, t } from "../../shared/i18n.ts";
import { playerName } from "../../shared/playerName.ts";
import { formatDistance } from "../runs/format.ts";
import { refreshTrade } from "./tradeState.ts";

const AMOUNT_STEP = 10;

export function routeCard(route: TradeRoute, trade: Trade, minShipment: number): HTMLElement[] {
  return [
    el("div", {}, el("h2", {}, destinationName(route)), el("p", { class: "muted" }, t("trade.route"))),
    factList(
      [
        [t("trade.length"), formatDistance(route.lengthMeters, language)],
        [t("trade.capacity"), t("trade.perDay", { amount: formatNumber(route.capacityPerDay) })],
        [t("trade.freeToday"), formatNumber(route.freeCapacityToday)],
      ],
      "facts",
    ),
    shipmentForm(route, mostToSend(route, trade), minShipment),
  ];
}

export function destinationName({ destination }: TradeRoute): string {
  return destination.type === "base" ? playerName(destination.owner) : destination.name;
}

export function mostToSend(route: TradeRoute, trade: Trade): number {
  return Math.floor(Math.min(route.freeCapacityToday, trade.goods));
}

function shipmentForm(route: TradeRoute, most: number, least: number): HTMLElement {
  if (most < least) {
    return el("p", { class: "muted" }, t("trade.tooLittle", { amount: formatNumber(least) }));
  }
  const amount = el("output", {}, formatNumber(most));
  const range = el("input", {
    type: "range",
    min: String(least),
    max: String(most),
    step: String(Math.min(AMOUNT_STEP, Math.max(most - least, 1))),
    value: String(most),
  });
  range.addEventListener("input", () => (amount.textContent = formatNumber(range.valueAsNumber)));
  const message = el("p", { class: "problem", role: "alert" });
  const button = el("button", { type: "submit", class: "primary" }, t("trade.send"));
  const label = el("label", { class: "field" }, el("span", {}, t("trade.amount"), " ", amount), range);
  const form = el("form", {}, label, message, button);
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const send = attempt(button, message, () => sendShipment(route.routeId, range.valueAsNumber));
    void send.then(async (isSent) => {
      if (!isSent) return;
      form.replaceChildren(el("p", { role: "status", class: "success" }, t("trade.sent")));
      await refreshTrade();
    });
  });
  return form;
}
