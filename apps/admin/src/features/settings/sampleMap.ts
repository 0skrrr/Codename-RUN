import { openArea } from "../../../../client/src/features/map/board/area.ts";
import { GameMap } from "../../../../client/src/features/map/gameMap.ts";
import { sampleGame } from "../../../../client/src/features/map/sample/sampleGame.ts";
import type { LngLat, PackedArea } from "../../../../client/src/features/map/types.ts";
import type { ModeTheme } from "../../../../client/src/shared/theme/types.ts";
import { call } from "../../shared/api.ts";
import { t } from "../../shared/i18n.ts";

const ZOOM = 12.9;

interface AreaSummary {
  id: string;
  center: { longitude: number; latitude: number };
}

export async function openSampleMap(container: HTMLElement, theme: ModeTheme): Promise<GameMap> {
  const { areas } = await call<{ areas: AreaSummary[] }>("GET", "map/areas");
  const [summary] = areas;
  if (!summary) throw new Error("The server has no map area");
  const area = openArea(await call<PackedArea>("GET", `map/areas/${summary.id}`));
  const center: LngLat = [summary.center.longitude, summary.center.latitude];
  const attribution = t("map.attribution");
  const map = await GameMap.open(container, { theme, center, zoom: ZOOM, attribution });
  const game = sampleGame(area, center, Date.now());
  map.setArea(area);
  map.setTerritory(game.territory);
  map.setPlaces(game.places);
  map.setTrade(game.trade);
  return map;
}
