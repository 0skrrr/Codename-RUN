import "@fontsource-variable/lexend";
import "./app.css";
import { GameMap } from "../../../../apps/client/src/features/map/gameMap.ts";
import { applyTheme } from "../../../../apps/client/src/shared/theme/applyTheme.ts";
import { currentLanguage, t } from "../i18n.ts";
import type { LngLat } from "../lab/geo.ts";
import { buildRoadGraph } from "../lab/roadGraph.ts";
import { AppPanel } from "./appPanel.ts";
import { type AppState, changedTheme, defaultState, loadState, saveState } from "./appState.ts";
import { themeFor } from "./catalog.ts";
import { buildDemoTown, type DemoTown } from "./demoTown.ts";
import { hexDescription, routeDescription } from "./descriptions.ts";
import { fullStrengthPercent, townOptions } from "./townSettings.ts";
import { loadZlinArea } from "./zlinArea.ts";

const MAP_FONT = "16px 'Lexend Variable'";
const START_CENTER: LngLat = [17.6667, 49.2265];
const START_ZOOM = 14.3;
const TOWN_RADIUS_METERS = 2_500;

document.documentElement.lang = currentLanguage;
document.title = t("appView.pageTitle");

const mapElement = requiredElement("app-map");
const panelElement = requiredElement("app-panel");
let state = loadState();
let refresh: ((change: Partial<AppState>) => void) | undefined;

const panel = new AppPanel(panelElement, {
  onChange: (change) => update(change, isWholeSetChanged(change)),
  onReset: () => update(defaultState(), true),
  onCopy: () => void copyChanges(),
});

showLook();
panel.render(state);
panel.showStatus(t("appView.loading"));
openMap().catch((error: unknown) => {
  console.error(error);
  panel.showStatus(t("appView.loadError"));
});

async function openMap(): Promise<void> {
  const [{ area, roads }] = await Promise.all([loadZlinArea(), document.fonts.load(MAP_FONT)]);
  const graph = buildRoadGraph(roads, START_CENTER, TOWN_RADIUS_METERS);
  let town: DemoTown;
  const map = await GameMap.open(mapElement, {
    theme: themeFor(state.theme, state.mode),
    center: START_CENTER,
    zoom: START_ZOOM,
    attribution: t("map.attribution"),
    onHexTap: (cell) => {
      map.select(cell);
      panel.showStatus(hexDescription(town, cell));
    },
    onRouteTap: (routeId) => panel.showStatus(routeDescription(town, routeId)),
  });
  const showTown = (): void => {
    town = buildDemoTown(graph, townOptions(state.town, Date.now()));
    map.setTerritory(town.territory, fullStrengthPercent(state.town));
    map.setPlaces(town.places);
    map.setTrade(town.trade);
  };
  map.setArea(area);
  showTown();
  panel.showStatus(t("appView.hint"));
  refresh = (change) => {
    if (change.mode || change.theme) map.setTheme(themeFor(state.theme, state.mode));
    if (change.town) showTown();
  };
}

function update(change: Partial<AppState>, shouldRender: boolean): void {
  const theme = { ...state.theme, ...change.theme };
  state = { ...state, ...change, theme, town: { ...state.town, ...change.town } };
  saveState(state);
  showLook();
  if (shouldRender) panel.render(state);
  refresh?.(change);
}

function isWholeSetChanged(change: Partial<AppState>): boolean {
  return change.mode !== undefined || change.look !== undefined;
}

function showLook(): void {
  applyTheme(document.documentElement, state.mode, themeFor(state.theme, state.mode).ui);
  mapElement.classList.toggle("phone", state.isPhoneSized);
}

async function copyChanges(): Promise<void> {
  const changes = JSON.stringify(changedTheme(state), null, 2);
  try {
    await navigator.clipboard.writeText(changes);
    panel.showStatus(t("appView.copied", { count: Object.keys(changedTheme(state)).length }));
  } catch {
    panel.showStatus(t("appView.copyError"));
  }
}

function requiredElement(id: string): HTMLElement {
  const found = document.getElementById(id);
  if (!found) throw new Error(`Missing #${id} element in app.html`);
  return found;
}
