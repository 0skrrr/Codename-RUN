import { newMapArea, savedMapArea, type SavedMapArea } from "../../../shared/api/commands.ts";
import { noteProblem } from "../../../shared/connection.ts";
import { el } from "../../../shared/dom.ts";
import { t } from "../../../shared/i18n.ts";
import type { Signal } from "../../../shared/signal.ts";
import type { ModeTheme } from "../../../shared/theme/types.ts";
import type { AppConfig } from "../../appConfig/types.ts";
import type { Shell } from "../../navigation/shell.ts";
import { openArea } from "../board/area.ts";
import { GameMap } from "../gameMap.ts";
import type { LngLat } from "../types.ts";
import { hexCard } from "./hexCard.ts";
import { LiveBoard } from "./liveBoard.ts";
import { MapCards } from "./mapCards.ts";
import { mountMapTools } from "./mapTools.ts";
import { savedView, saveView } from "./savedView.ts";

export interface MapScreen {
  readonly map: GameMap;
  readonly board: LiveBoard;
  readonly cards: MapCards;
}

interface MapScreenOptions {
  readonly shell: Shell;
  readonly config: Signal<AppConfig>;
  readonly theme: Signal<ModeTheme>;
  readonly canLocate: boolean;
  readonly onRouteTap: (routeId: string) => void;
}

const START_CENTER: LngLat = [17.6667, 49.2265];
const START_ZOOM = 14.3;
const MAP_FONT = "16px 'Lexend Variable'";
const RETRY_AREA_MS = 20_000;

export async function openMapScreen(options: MapScreenOptions): Promise<MapScreen> {
  const { shell, config, theme } = options;
  const cards = new MapCards(shell.cards);
  const view = savedView();
  let board: LiveBoard | undefined;
  await document.fonts.load(MAP_FONT);
  const map: GameMap = await GameMap.open(shell.map, {
    theme: theme.value,
    center: view?.center ?? START_CENTER,
    zoom: view?.zoom ?? START_ZOOM,
    attribution: t("map.attribution"),
    onHexTap: (hex) => {
      const content = hexCard(hex, config.value.rules, () => {
        cards.close();
        void board?.refresh();
      });
      void cards.open(content, () => map.select(undefined));
      map.select(hex);
    },
    onRouteTap: options.onRouteTap,
    onMove: () => {
      board?.viewMoved();
      if (board) saveView({ center: map.center, zoom: map.zoom });
    },
  });
  board = new LiveBoard(map, config);
  theme.subscribe((active) => map.setTheme(active));
  mountMapTools(shell.mapTools, map, options.canLocate, (text) => {
    void cards.open([el("p", {}, text)]);
  });
  void showArea(map, board, view === null);
  return { map, board, cards };
}

async function showArea(map: GameMap, board: LiveBoard, isFirstVisit: boolean): Promise<void> {
  const show = ({ area, packed }: SavedMapArea) => {
    map.setArea(openArea(packed));
    board.setArea(area);
  };
  const saved = await savedMapArea().catch(() => null);
  if (saved) show(saved);
  try {
    const fresh = await newMapArea();
    if (fresh) show(fresh);
    if (!fresh || !isFirstVisit) return;
    const { longitude, latitude } = fresh.area.center;
    map.showPoint([longitude, latitude], START_ZOOM);
  } catch (error) {
    noteProblem(error);
    setTimeout(() => void showArea(map, board, isFirstVisit && !saved), RETRY_AREA_MS);
  }
}
