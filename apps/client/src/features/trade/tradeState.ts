import { fetchTrade } from "../../shared/api/commands.ts";
import type { Trade } from "../../shared/api/types.ts";
import { load } from "../../shared/connection.ts";
import { Signal } from "../../shared/signal.ts";

const REFRESH_INTERVAL_MS = 60_000;

export const trade = new Signal<Trade | null>(null);

export async function refreshTrade(): Promise<void> {
  const current = await load(fetchTrade);
  if (current) trade.set(current);
}

export function keepTradeFresh(isOn: () => boolean): void {
  setInterval(() => {
    if (!document.hidden && isOn()) void refreshTrade();
  }, REFRESH_INTERVAL_MS);
}
