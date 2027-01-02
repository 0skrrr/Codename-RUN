import { Popup, type LngLatLike, type Map as MapLibreMap } from "maplibre-gl";
import { t } from "../i18n.ts";
import type { TradeRouteDetails } from "./labController.ts";

const PERCENT = 100;

export function showTradeRoutePopup(map: MapLibreMap, at: LngLatLike, details: TradeRouteDetails): Popup {
  return new Popup({ closeButton: true, maxWidth: "none" }).setLngLat(at).setDOMContent(popupContent(details)).addTo(map);
}

function popupContent(details: TradeRouteDetails): HTMLElement {
  const usedPercent = details.bandwidth === 0 ? 0 : Math.round((details.used / details.bandwidth) * PERCENT);
  const container = document.createElement("div");
  container.className = "trade-popup";
  const list = document.createElement("dl");
  list.append(
    ...row(t("lab.tradeRoute.bandwidthHere"), t("lab.tradeRoute.perHour", { amount: details.bandwidthHere })),
    ...row(t("lab.tradeRoute.bandwidth"), t("lab.tradeRoute.perHour", { amount: details.bandwidth })),
    ...row(t("lab.tradeRoute.used"), t("lab.tradeRoute.usedValue", { amount: details.used, percent: usedPercent })),
    ...row(t("lab.tradeRoute.yours"), t("lab.tradeRoute.perHour", { amount: details.yours })),
    ...row(t("lab.tradeRoute.shipments"), t("lab.tradeRoute.shipmentCount", { count: details.shipments })),
  );
  container.append(heading(), usageBar(usedPercent), list);
  return container;
}

function heading(): HTMLElement {
  const title = document.createElement("strong");
  title.textContent = t("lab.tradeRoute.title");
  return title;
}

function usageBar(usedPercent: number): HTMLElement {
  const bar = document.createElement("meter");
  bar.min = 0;
  bar.max = PERCENT;
  bar.value = usedPercent;
  bar.setAttribute("aria-label", t("lab.tradeRoute.used"));
  return bar;
}

function row(label: string, value: string): HTMLElement[] {
  const term = document.createElement("dt");
  term.textContent = label;
  const description = document.createElement("dd");
  description.textContent = value;
  return [term, description];
}
