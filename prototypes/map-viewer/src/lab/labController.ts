import { getHexagonAreaAvg, getHexagonEdgeLengthAvg } from "h3-js";
import type { Map as MapLibreMap, PointLike } from "maplibre-gl";
import { featureCollection, type LngLat } from "./geo.ts";
import {
  aggregateOwnership,
  boardResolution,
  displayResolution,
  fillTerritory,
  fullyOwned,
  gridFeatures,
  runFeatures,
  territoryFeatures,
  territoryOwnership,
  type Bounds,
} from "./hexes.ts";
import { addLabLayers, applyLabSettings, LAB_SOURCES, setLabData, TRADE_ROUTE_LAYERS } from "./labLayers.ts";
import { absorbIslands } from "./islands.ts";
import { packetFeatures, toPacketRoute, type PacketRoute } from "./packets.ts";
import { colorPlayers, type ColoredPlayer } from "./playerColors.ts";
import { buildRoadGraph, type RoadGraph } from "./roadGraph.ts";
import { generateScenario, usedBandwidth, YOUR_PLAYER_ID, type Scenario, type TradeRoute } from "./scenario.ts";
import { terrainFeatures, type TerrainIndex } from "./terrain.ts";
import { loadTerrainIndex, type LayerUrls } from "./terrainSource.ts";
import { playerColorOptions, tileShape } from "./settingsOptions.ts";
import { tradeRouteFeatures } from "./tradeHexes.ts";
import { tradeRouteResolution, type SettingKey, type Settings } from "./settings.ts";

export interface LabInfo {
  players: number;
  runs: number;
  tradeRoutes: number;
  territoryHexes: number;
  hexEdgeMeters: number;
  hexAreaSquareMeters: number;
  tradeHexEdgeMeters: number | undefined;
  gridHidden: boolean;
  roadsMissing: boolean;
  simplifiedResolution: number | undefined;
  simplifiedEdgeMeters: number;
}

export interface LabController {
  update(settings: Settings, changedKey?: SettingKey): void;
  tradeRouteAt(point: PointLike): TradeRouteDetails | undefined;
  mapCenter(): LngLat;
}

const MAX_GRID_CELLS = 25_000;
const METERS_PER_KILOMETER = 1_000;
const PERCENT = 100;
const SQUARE_METERS_PER_SQUARE_KILOMETER = 1_000_000;
const PACKET_METERS_PER_SECOND = 120;
const MILLISECONDS_PER_SECOND = 1_000;
const CLICK_TOLERANCE_PIXELS = 6;
const EXCLUDED_ROAD_KINDS: ReadonlySet<string> = new Set(["motorway", "motorway_link", "trunk", "trunk_link"]);
const HEX_DATA_KEYS: ReadonlySet<SettingKey> = new Set(["hexGrid.resolution", "territory.growth"]);
const TERRITORY_SHAPE_KEYS: ReadonlySet<SettingKey> = new Set([
  "territory.smoothing",
  "board.enabled",
  "board.tileScale",
  "board.tileRounding",
]);
const BOARD_KEYS: ReadonlySet<SettingKey> = new Set([
  "board.enabled",
  "board.tileScale",
  "board.tileRounding",
  "hexGrid.resolution",
]);
const TRADE_HEX_KEYS: ReadonlySet<SettingKey> = new Set([
  "tradeRoutes.hexFollowsGrid",
  "tradeRoutes.hexResolution",
  "tradeRoutes.widthMode",
  "tradeRoutes.hexScale",
  "tradeRoutes.hexRounding",
]);

export interface TradeRouteDetails {
  bandwidthHere: number;
  bandwidth: number;
  used: number;
  yours: number;
  shipments: number;
}

export async function createLab(
  map: MapLibreMap,
  layerUrls: LayerUrls,
  initialSettings: Settings,
  baseLayerIds: readonly string[],
  onInfo: (info: LabInfo) => void,
): Promise<LabController> {
  addLabLayers(map);
  const roadLines = layerUrls.roads ? await loadWalkableRoads(layerUrls.roads) : [];

  let settings = initialSettings;
  let graph: RoadGraph | undefined;
  let graphCenterKey = "";
  let scenario: Scenario = { players: [], runs: [], tradeRoutes: [] };
  let players: ColoredPlayer[] = [];
  let territoryHexes = 0;
  let baseOwners = new Map<string, number>();
  let territoryResolution = -1;
  let gridHidden = false;
  let packetRoutes: PacketRoute[] = [];
  let terrain: Promise<TerrainIndex> | undefined;

  const center = (): LngLat => [settings["scenario.centerLongitude"], settings["scenario.centerLatitude"]];

  const rebuildScenario = (): void => {
    const key = `${center().join(",")}:${settings["scenario.areaKm"]}`;
    if (!graph || key !== graphCenterKey) {
      graph = buildRoadGraph(roadLines, center(), settings["scenario.areaKm"] * METERS_PER_KILOMETER);
      graphCenterKey = key;
    }
    scenario = generateScenario(graph, {
      seed: settings["scenario.seed"],
      players: settings["scenario.players"],
      runsPerPlayer: settings["scenario.runsPerPlayer"],
      runLengthMeters: settings["scenario.runLengthKm"] * METERS_PER_KILOMETER,
      tradeRoutes: settings["scenario.tradeRoutes"],
      bandwidthVariation: settings["scenario.bandwidthVariation"] / PERCENT,
    });
    packetRoutes = scenario.tradeRoutes.map(toPacketRoute);
  };

  const currentDisplayResolution = (): number => {
    const base = settings["hexGrid.resolution"];
    if (!settings["simplify.enabled"]) return base;
    return displayResolution(base, map.getZoom(), map.getCenter().lat, settings["simplify.minHexPixels"]);
  };

  const rebuildTerritory = (): void => {
    territoryResolution = currentDisplayResolution();
    const owned =
      territoryResolution < settings["hexGrid.resolution"]
        ? aggregateOwnership(baseOwners, territoryResolution, settings["simplify.minShare"], settings["simplify.rule"])
        : fullyOwned(baseOwners);
    setLabData(map, LAB_SOURCES.territory, territoryFeatures(owned, players, settings["territory.smoothing"], tileShape(settings)));
  };

  const rebuildHexData = (): void => {
    const resolution = settings["hexGrid.resolution"];
    const filled = fillTerritory(
      territoryOwnership(scenario.runs, resolution, settings["territory.growth"]),
      center(),
      settings["scenario.areaKm"] * METERS_PER_KILOMETER,
      settings["scenario.fillPercent"] / PERCENT,
      resolution,
    );
    baseOwners = absorbIslands(filled, settings["scenario.minIslandHexes"]);
    territoryHexes = baseOwners.size;
    recolorPlayers();
    rebuildTradeRoutes();
  };

  const recolorPlayers = (): void => {
    players = colorPlayers(scenario.players, baseOwners, playerColorOptions(settings));
    rebuildTerritory();
    const runs = runFeatures(scenario.runs, players, settings["hexGrid.resolution"]);
    setLabData(map, LAB_SOURCES.runLines, runs.lines);
    setLabData(map, LAB_SOURCES.runCells, runs.cells);
  };

  const rebuildTradeRoutes = (): void => {
    const trade = tradeRouteFeatures(
      scenario.tradeRoutes,
      tradeRouteResolution(settings),
      settings["tradeRoutes.widthMode"] === "bandwidth",
      { scale: settings["tradeRoutes.hexScale"], rounding: settings["tradeRoutes.hexRounding"] },
    );
    setLabData(map, LAB_SOURCES.tradeLines, trade.lines);
    setLabData(map, LAB_SOURCES.tradeCells, trade.cells);
  };

  const rebuildGrid = (): void => {
    const bounds = map.getBounds().toArray().flat() as Bounds;
    const followsSimplified = settings["simplify.enabled"] && settings["simplify.gridFollows"];
    const resolution = followsSimplified ? currentDisplayResolution() : settings["hexGrid.resolution"];
    const grid = gridFeatures(bounds, resolution, MAX_GRID_CELLS);
    gridHidden = grid === undefined;
    setLabData(map, LAB_SOURCES.grid, grid ?? featureCollection([]));
  };

  const rebuildBoard = async (): Promise<void> => {
    if (!settings["board.enabled"]) return;
    terrain ??= loadTerrainIndex(layerUrls);
    const index = await terrain;
    const bounds = map.getBounds().toArray().flat() as Bounds;
    const resolution = boardResolution(bounds, currentDisplayResolution(), MAX_GRID_CELLS);
    setLabData(map, LAB_SOURCES.terrain, terrainFeatures(index, bounds, resolution, tileShape(settings)));
  };

  const reportInfo = (): void => {
    const resolution = settings["hexGrid.resolution"];
    const simplified = territoryResolution < resolution ? territoryResolution : undefined;
    const tradeResolution = tradeRouteResolution(settings);
    onInfo({
      players: scenario.players.length,
      runs: scenario.runs.length,
      tradeRoutes: scenario.tradeRoutes.length,
      territoryHexes,
      hexEdgeMeters: getHexagonEdgeLengthAvg(resolution, "m"),
      hexAreaSquareMeters: getHexagonAreaAvg(resolution, "km2") * SQUARE_METERS_PER_SQUARE_KILOMETER,
      tradeHexEdgeMeters: tradeResolution === resolution ? undefined : getHexagonEdgeLengthAvg(tradeResolution, "m"),
      gridHidden: settings["hexGrid.enabled"] && gridHidden,
      roadsMissing: roadLines.length === 0,
      simplifiedResolution: simplified,
      simplifiedEdgeMeters: simplified === undefined ? 0 : getHexagonEdgeLengthAvg(simplified, "m"),
    });
  };

  const animatePackets = (time: number): void => {
    if (settings["tradeRoutes.enabled"] && settings["tradeRoutes.packets"]) {
      const travelled = (time / MILLISECONDS_PER_SECOND) * PACKET_METERS_PER_SECOND * settings["tradeRoutes.packetSpeed"];
      setLabData(map, LAB_SOURCES.packets, featureCollection(packetRoutes.flatMap((route) => packetFeatures(route, travelled))));
    }
    window.requestAnimationFrame(animatePackets);
  };

  rebuildScenario();
  rebuildHexData();
  rebuildGrid();
  void rebuildBoard();
  applyLabSettings(map, settings, baseLayerIds);
  reportInfo();
  map.on("moveend", () => {
    if (currentDisplayResolution() !== territoryResolution) rebuildTerritory();
    rebuildGrid();
    void rebuildBoard();
    reportInfo();
  });
  window.requestAnimationFrame(animatePackets);

  return {
    update(next, changedKey) {
      settings = next;
      const scenarioChanged = changedKey === undefined || changedKey.startsWith("scenario.");
      if (scenarioChanged) rebuildScenario();
      const simplifyChanged = changedKey?.startsWith("simplify.") ?? false;
      if (scenarioChanged || (changedKey !== undefined && HEX_DATA_KEYS.has(changedKey))) rebuildHexData();
      else if (changedKey?.startsWith("colors.")) recolorPlayers();
      else if (simplifyChanged || (changedKey !== undefined && TERRITORY_SHAPE_KEYS.has(changedKey))) rebuildTerritory();
      else if (changedKey !== undefined && TRADE_HEX_KEYS.has(changedKey)) rebuildTradeRoutes();
      if (changedKey === undefined || changedKey === "hexGrid.resolution" || simplifyChanged) rebuildGrid();
      if (changedKey === undefined || BOARD_KEYS.has(changedKey) || simplifyChanged) void rebuildBoard();
      applyLabSettings(map, settings, baseLayerIds);
      reportInfo();
    },
    tradeRouteAt(point) {
      if (!settings["tradeRoutes.enabled"]) return undefined;
      const hit = map.queryRenderedFeatures(clickArea(point), { layers: [...TRADE_ROUTE_LAYERS] })[0];
      const route = scenario.tradeRoutes.find((candidate) => candidate.id === hit?.properties["routeId"]);
      return route ? routeDetails(route, Number(hit?.properties["bandwidth"])) : undefined;
    },
    mapCenter() {
      const { lng, lat } = map.getCenter();
      return [lng, lat];
    },
  };
}

async function loadWalkableRoads(url: string): Promise<LngLat[][]> {
  try {
    const response = await fetch(url);
    if (!response.ok) return [];
    const collection = (await response.json()) as {
      features?: { geometry?: { type?: string; coordinates?: LngLat[] }; properties?: { kind?: string } }[];
    };
    return (collection.features ?? [])
      .filter((feature) => feature.geometry?.type === "LineString" && !EXCLUDED_ROAD_KINDS.has(feature.properties?.kind ?? ""))
      .map((feature) => feature.geometry?.coordinates ?? []);
  } catch {
    return [];
  }
}

function routeDetails(route: TradeRoute, bandwidthHere: number): TradeRouteDetails {
  const yours = route.shipments.filter((shipment) => shipment.ownerId === YOUR_PLAYER_ID);
  return {
    bandwidthHere,
    bandwidth: route.bandwidth,
    used: usedBandwidth(route),
    yours: yours.reduce((sum, shipment) => sum + shipment.amount, 0),
    shipments: route.shipments.length,
  };
}

function clickArea(point: PointLike): [PointLike, PointLike] {
  const [x, y] = Array.isArray(point) ? point : [point.x, point.y];
  return [
    [x - CLICK_TOLERANCE_PIXELS, y - CLICK_TOLERANCE_PIXELS],
    [x + CLICK_TOLERANCE_PIXELS, y + CLICK_TOLERANCE_PIXELS],
  ];
}
