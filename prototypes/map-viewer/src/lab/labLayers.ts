import type {
  ExpressionSpecification,
  GeoJSONSource,
  LayerSpecification,
  Map as MapLibreMap,
} from "maplibre-gl";
import { BASE_MAP_PALETTES } from "../basemapPalettes.ts";
import { themePaint } from "../mapStyle.ts";
import { applyBoard, boardRoadLayers, boardTileLayer, TERRAIN_SOURCE } from "./boardLayers.ts";
import { featureCollection, type LabFeatureCollection } from "./geo.ts";
import { addResourceIcons } from "./resourceIcons.ts";
import type { Settings } from "./settings.ts";

export const LAB_SOURCES = {
  terrain: TERRAIN_SOURCE,
  grid: "lab-grid",
  territory: "lab-territory",
  runLines: "lab-run-lines",
  runCells: "lab-run-cells",
  tradeLines: "lab-trade-lines",
  tradeCells: "lab-trade-cells",
  packets: "lab-packets",
} as const;

type LabSource = (typeof LAB_SOURCES)[keyof typeof LAB_SOURCES];

const LAYER = {
  grid: "lab-grid-line",
  territoryFill: "lab-territory-fill",
  territoryExtrusion: "lab-territory-extrusion",
  territoryGlow: "lab-territory-glow",
  territoryOutline: "lab-territory-outline",
  runCells: "lab-run-cells",
  runLine: "lab-run-line",
  tradeCells: "lab-trade-cells",
  tradeCellOutline: "lab-trade-cell-outline",
  tradeExtrusion: "lab-trade-extrusion",
  tradeLine: "lab-trade-line",
  packets: "lab-packets",
  buildingExtrusion: "lab-building-extrusion",
} as const;

const BUILDINGS_SOURCE = "osm-buildings";
const ROADS_SOURCE = "osm-roads";
const TRADE_HEX_OUTLINE_WIDTH = 1.5;
const BUILDINGS_MIN_ZOOM = 13;
const PACKET_SIZE_FOR_FULL_ICON = 4;
const RUN_CELL_OPACITY_FACTOR = 0.5;
const MIN_TRADE_EXTRUSION_FACTOR = 0.1;
const DASHED_LINE: [number, number] = [2, 1.5];
const SOLID_LINE: [number, number] = [1, 0];
const BASE_OPACITY_PROPERTIES: Readonly<Record<string, "fill-opacity" | "line-opacity">> = {
  fill: "fill-opacity",
  line: "line-opacity",
};

const GLOW_OPACITY = 0.9;
const GLOW_BLUR_SHARE = 0.6;
const GLOW_FULL_ZOOM = 14;
const TERRITORY_TILE_BUFFER = 256;
const PLAYER_OPACITY: ExpressionSpecification = ["get", "opacity"];
const SHARE: ExpressionSpecification = ["get", "share"];

export const TRADE_ROUTE_LAYERS: readonly string[] = [LAYER.tradeLine, LAYER.tradeCells, LAYER.tradeExtrusion];

export function addLabLayers(map: MapLibreMap): void {
  addResourceIcons(map);
  for (const source of Object.values(LAB_SOURCES)) {
    map.addSource(source, {
      type: "geojson",
      data: featureCollection([]),
      ...(source === LAB_SOURCES.territory ? { buffer: TERRITORY_TILE_BUFFER } : {}),
    });
  }
  for (const layer of labLayerSpecifications(map.getSource(BUILDINGS_SOURCE) !== undefined, map.getSource(ROADS_SOURCE) !== undefined)) map.addLayer(layer);
}

export function setLabData(map: MapLibreMap, source: LabSource, data: LabFeatureCollection): void {
  (map.getSource(source) as GeoJSONSource | undefined)?.setData(data);
}

export function applyLabSettings(map: MapLibreMap, settings: Settings, baseLayerIds: readonly string[]): void {
  const extruded = settings["view.mode"] === "extruded";
  applyBaseMap(map, settings, baseLayerIds, extruded);
  applyBoard(map, settings);
  applyGrid(map, settings);
  applyTerritory(map, settings, extruded);
  applyRuns(map, settings);
  applyTradeRoutes(map, settings, extruded);
  if (Math.round(map.getPitch()) !== settings["view.pitch"]) map.easeTo({ pitch: settings["view.pitch"] });
}

function applyBaseMap(map: MapLibreMap, settings: Settings, baseLayerIds: readonly string[], extruded: boolean): void {
  const theme = settings["baseMap.theme"];
  for (const { layerId, property, value } of themePaint(theme)) {
    if (map.getLayer(layerId)) map.setPaintProperty(layerId, property, value);
  }
  for (const id of baseLayerIds) {
    const property = BASE_OPACITY_PROPERTIES[map.getLayer(id)?.type ?? ""];
    if (property) map.setPaintProperty(id, property, settings["baseMap.opacity"]);
  }
  if (!map.getLayer(LAYER.buildingExtrusion)) return;
  setVisible(map, LAYER.buildingExtrusion, extruded && settings["baseMap.extrudeBuildings"]);
  map.setPaintProperty(LAYER.buildingExtrusion, "fill-extrusion-color", BASE_MAP_PALETTES[theme].building);
  map.setPaintProperty(LAYER.buildingExtrusion, "fill-extrusion-height", settings["baseMap.buildingHeight"]);
  map.setPaintProperty(LAYER.buildingExtrusion, "fill-extrusion-opacity", settings["baseMap.opacity"]);
}

function applyGrid(map: MapLibreMap, settings: Settings): void {
  setVisible(map, LAYER.grid, settings["hexGrid.enabled"]);
  map.setPaintProperty(LAYER.grid, "line-color", settings["hexGrid.lineColor"]);
  map.setPaintProperty(LAYER.grid, "line-width", settings["hexGrid.lineWidth"]);
  map.setPaintProperty(LAYER.grid, "line-opacity", settings["hexGrid.lineOpacity"]);
}

function applyTerritory(map: MapLibreMap, settings: Settings, extruded: boolean): void {
  const enabled = settings["territory.enabled"];
  const style = settings["territory.style"];
  const showFill = enabled && style !== "outline";
  const showOutline = enabled && style !== "fill";
  setVisible(map, LAYER.territoryFill, showFill && !extruded);
  setVisible(map, LAYER.territoryExtrusion, showFill && extruded);
  setVisible(map, LAYER.territoryOutline, showOutline);
  applyGlow(map, settings, enabled && style === "glow" && !extruded);
  const isMergedFill = settings["territory.smoothing"] > 0 || style === "glow";
  map.setFilter(LAYER.territoryFill, ["==", ["get", "shape"], isMergedFill ? "merged" : "cell"]);

  const fillOpacity = settings["territory.fillOpacity"];
  map.setPaintProperty(
    LAYER.territoryFill,
    "fill-opacity",
    ["*", fillOpacity, PLAYER_OPACITY, settings["simplify.fadeByShare"] ? ["coalesce", ["get", "share"], 1] : 1],
  );
  map.setPaintProperty(LAYER.territoryExtrusion, "fill-extrusion-opacity", settings["territory.fillOpacity"]);
  const height = settings["territory.height"];
  map.setPaintProperty(
    LAYER.territoryExtrusion,
    "fill-extrusion-height",
    settings["territory.heightByPlayer"] ? ["*", height, ["get", "heightFactor"]] : height,
  );
  map.setPaintProperty(LAYER.territoryOutline, "line-width", ["*", settings["territory.outlineWidth"], ["get", "borderScale"]]);
  const outlineShape = settings["territory.border"] === "merged" ? "merged" : "cell";
  map.setFilter(LAYER.territoryOutline, ["==", ["get", "shape"], outlineShape]);
}

function applyGlow(map: MapLibreMap, settings: Settings, isVisible: boolean): void {
  const width = settings["territory.glowWidth"];
  setVisible(map, LAYER.territoryGlow, isVisible && width > 0);
  map.setPaintProperty(LAYER.territoryGlow, "line-width", byZoom(width));
  map.setPaintProperty(LAYER.territoryGlow, "line-offset", byZoom(width / 2));
  map.setPaintProperty(LAYER.territoryGlow, "line-blur", byZoom(width * GLOW_BLUR_SHARE));
  map.setPaintProperty(LAYER.territoryGlow, "line-opacity", ["*", GLOW_OPACITY, PLAYER_OPACITY]);
}

function byZoom(width: number): ExpressionSpecification {
  return ["interpolate", ["exponential", 2], ["zoom"], 11, width / 4, GLOW_FULL_ZOOM, width, 17, width * 3];
}

function applyRuns(map: MapLibreMap, settings: Settings): void {
  const enabled = settings["runs.enabled"];
  const style = settings["runs.style"];
  setVisible(map, LAYER.runLine, enabled && style !== "hexes");
  setVisible(map, LAYER.runCells, enabled && style !== "line");
  map.setPaintProperty(LAYER.runLine, "line-width", settings["runs.lineWidth"]);
  map.setPaintProperty(LAYER.runLine, "line-opacity", settings["runs.opacity"]);
  map.setPaintProperty(LAYER.runLine, "line-dasharray", settings["runs.dashed"] ? DASHED_LINE : SOLID_LINE);
  map.setPaintProperty(LAYER.runCells, "fill-opacity", settings["runs.opacity"] * RUN_CELL_OPACITY_FACTOR);
}

function applyTradeRoutes(map: MapLibreMap, settings: Settings, extruded: boolean): void {
  const enabled = settings["tradeRoutes.enabled"];
  const style = settings["tradeRoutes.style"];
  const showCells = enabled && style !== "line";
  setVisible(map, LAYER.tradeLine, enabled && style !== "hexChain");
  setVisible(map, LAYER.tradeCells, showCells && !extruded);
  setVisible(map, LAYER.tradeCellOutline, showCells && !extruded);
  map.setPaintProperty(LAYER.tradeCellOutline, "line-color", settings["tradeRoutes.outlineColor"]);
  setVisible(map, LAYER.tradeExtrusion, showCells && extruded);
  setVisible(map, LAYER.packets, enabled && settings["tradeRoutes.packets"]);

  const color = tradeColor(settings);
  map.setPaintProperty(LAYER.tradeLine, "line-color", color);
  map.setPaintProperty(LAYER.tradeCells, "fill-color", color);
  map.setPaintProperty(LAYER.tradeExtrusion, "fill-extrusion-color", color);
  map.setPaintProperty(LAYER.tradeLine, "line-width", tradeWidth(settings));
  const opacity = settings["tradeRoutes.opacity"];
  const opacityByOwner: ExpressionSpecification = ["case", ["==", ["get", "yours"], 1], opacity, opacity * settings["tradeRoutes.othersOpacity"]];
  map.setPaintProperty(LAYER.tradeLine, "line-opacity", opacityByOwner);
  map.setPaintProperty(LAYER.tradeCells, "fill-opacity", opacityByOwner);
  map.setPaintProperty(LAYER.tradeCellOutline, "line-opacity", opacityByOwner);
  map.setPaintProperty(LAYER.tradeExtrusion, "fill-extrusion-opacity", settings["tradeRoutes.opacity"]);
  map.setLayoutProperty(LAYER.packets, "icon-size", settings["tradeRoutes.packetSize"] / PACKET_SIZE_FOR_FULL_ICON);
  map.setPaintProperty(LAYER.tradeExtrusion, "fill-extrusion-height", [
    "*",
    settings["tradeRoutes.maxHeight"],
    ["max", MIN_TRADE_EXTRUSION_FACTOR, SHARE],
  ]);
}

function tradeColor(settings: Settings): ExpressionSpecification | string {
  if (settings["tradeRoutes.colorMode"] === "fixed") return settings["tradeRoutes.color"];
  return [
    "interpolate",
    ["linear"],
    SHARE,
    0,
    settings["tradeRoutes.lowBandwidthColor"],
    1,
    settings["tradeRoutes.highBandwidthColor"],
  ];
}

function tradeWidth(settings: Settings): ExpressionSpecification | number {
  const minimum = settings["tradeRoutes.minWidth"];
  if (settings["tradeRoutes.widthMode"] === "fixed") return minimum;
  const maximum = Math.max(minimum, settings["tradeRoutes.maxWidth"]);
  return ["interpolate", ["linear"], SHARE, 0, minimum, 1, maximum];
}

function setVisible(map: MapLibreMap, layerId: string, visible: boolean): void {
  if (map.getLayer(layerId)) map.setLayoutProperty(layerId, "visibility", visible ? "visible" : "none");
}

function labLayerSpecifications(hasBuildings: boolean, hasRoads: boolean): LayerSpecification[] {
  const color: ExpressionSpecification = ["get", "color"];
  const layers: LayerSpecification[] = [
    boardTileLayer(),
    { id: LAYER.grid, type: "line", source: LAB_SOURCES.grid, paint: {} },
    { id: LAYER.territoryFill, type: "fill", source: LAB_SOURCES.territory, filter: ["==", ["get", "shape"], "cell"], paint: { "fill-color": color } },
    {
      id: LAYER.territoryExtrusion,
      type: "fill-extrusion",
      source: LAB_SOURCES.territory,
      filter: ["==", ["get", "shape"], "cell"],
      paint: { "fill-extrusion-color": color, "fill-extrusion-base": 0 },
    },
    {
      id: LAYER.territoryGlow,
      type: "line",
      source: LAB_SOURCES.territory,
      filter: ["==", ["get", "shape"], "merged"],
      layout: { "line-join": "round" },
      paint: { "line-color": color },
    },
    { id: LAYER.territoryOutline, type: "line", source: LAB_SOURCES.territory, layout: { "line-join": "round" }, paint: { "line-color": ["get", "borderColor"] } },
    ...(hasRoads ? boardRoadLayers() : []),
    { id: LAYER.runCells, type: "fill", source: LAB_SOURCES.runCells, paint: { "fill-color": color } },
    { id: LAYER.tradeCells, type: "fill", source: LAB_SOURCES.tradeCells, paint: {} },
    { id: LAYER.tradeCellOutline, type: "line", source: LAB_SOURCES.tradeCells, paint: { "line-width": ["interpolate", ["linear"], ["zoom"], 12, TRADE_HEX_OUTLINE_WIDTH / 3, 15, TRADE_HEX_OUTLINE_WIDTH] } },
    { id: LAYER.tradeExtrusion, type: "fill-extrusion", source: LAB_SOURCES.tradeCells, paint: { "fill-extrusion-base": 0 } },
    { id: LAYER.tradeLine, type: "line", source: LAB_SOURCES.tradeLines, layout: { "line-cap": "round", "line-join": "round" }, paint: {} },
    { id: LAYER.runLine, type: "line", source: LAB_SOURCES.runLines, layout: { "line-cap": "round", "line-join": "round" }, paint: { "line-color": color } },
    {
      id: LAYER.packets,
      type: "symbol",
      source: LAB_SOURCES.packets,
      layout: { "icon-image": ["get", "resource"], "icon-allow-overlap": true, "icon-ignore-placement": true },
    },
  ];
  if (!hasBuildings) return layers;
  return [
    {
      id: LAYER.buildingExtrusion,
      type: "fill-extrusion",
      source: BUILDINGS_SOURCE,
      minzoom: BUILDINGS_MIN_ZOOM,
      paint: { "fill-extrusion-base": 0 },
    },
    ...layers,
  ];
}
