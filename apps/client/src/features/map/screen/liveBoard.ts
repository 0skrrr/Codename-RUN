import { fetchPlaces, fetchTerritory } from "../../../shared/api/commands.ts";
import type { MapArea } from "../../../shared/api/types.ts";
import { load } from "../../../shared/connection.ts";
import type { Signal } from "../../../shared/signal.ts";
import type { AppConfig } from "../../appConfig/types.ts";
import type { GameMap } from "../gameMap.ts";
import type { Bounds } from "../types.ts";
import { territoryBox } from "./territoryBox.ts";

const SETTLE_MS = 350;
const REFRESH_INTERVAL_MS = 30_000;
const PERCENT_PER_STRENGTH = 100;

export class LiveBoard {
  readonly #map: GameMap;
  readonly #config: Signal<AppConfig>;
  #area: MapArea | null = null;
  #settling: number | undefined;
  #latestRequest = 0;

  constructor(map: GameMap, config: Signal<AppConfig>) {
    this.#map = map;
    this.#config = config;
    setInterval(() => {
      if (!document.hidden) void this.refresh();
    }, REFRESH_INTERVAL_MS);
  }

  setArea(area: MapArea): void {
    this.#area = area;
    void this.refresh();
  }

  viewMoved(): void {
    clearTimeout(this.#settling);
    this.#settling = window.setTimeout(() => void this.#showTerritory(), SETTLE_MS);
  }

  async refresh(): Promise<void> {
    await Promise.all([this.#showTerritory(), this.#showPlaces()]);
  }

  async #showTerritory(): Promise<void> {
    const request = ++this.#latestRequest;
    const { bounds, resolution } = territoryBox(this.#map.bounds);
    const territory = await load(() => fetchTerritory(bounds, resolution));
    if (!territory || request !== this.#latestRequest) return;
    const fullStrength = this.#config.value.rules.hexes.maxStrength * PERCENT_PER_STRENGTH;
    this.#map.setTerritory(territory, fullStrength);
  }

  async #showPlaces(): Promise<void> {
    if (!this.#area) return;
    const { west, south, east, north } = this.#area.bounds;
    const box: Bounds = [west, south, east, north];
    const places = await load(() => fetchPlaces(box));
    if (places) this.#map.setPlaces(places);
  }
}
