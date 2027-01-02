import type { ExpressionSpecification, LayerSpecification, Map as MapLibreMap } from "maplibre-gl";
import { BOARD_PALETTES, type BoardPalette } from "../basemapPalettes.ts";
import { MAJOR_ROAD_KINDS, PATH_KINDS, SECONDARY_ROAD_KINDS, sourceId } from "../mapStyle.ts";
import type { Settings } from "./settings.ts";

export const TERRAIN_SOURCE = "lab-terrain";

const LAYER = {
  tiles: "lab-board-tiles",
  roadCasing: "lab-board-road-casing",
  roads: "lab-board-roads",
  paths: "lab-board-paths",
} as const;

const PATHS_MIN_ZOOM = 13;
const ROAD_FADE_ZOOMS = 0.5;
const MAIN_ROAD_KINDS = [...MAJOR_ROAD_KINDS, ...SECONDARY_ROAD_KINDS];
const IS_PATH: ExpressionSpecification = ["in", ["get", "kind"], ["literal", PATH_KINDS]];
const IS_MAIN_ROAD: ExpressionSpecification = ["in", ["get", "kind"], ["literal", MAIN_ROAD_KINDS]];

export function boardTileLayer(): LayerSpecification {
  return { id: LAYER.tiles, type: "fill", source: TERRAIN_SOURCE, paint: {} };
}

export function boardRoadLayers(): LayerSpecification[] {
  const source = sourceId("roads");
  const layout = { "line-cap": "round", "line-join": "round" } as const;
  return [
    { id: LAYER.paths, type: "line", source, minzoom: PATHS_MIN_ZOOM, filter: IS_PATH, paint: { "line-dasharray": [2, 1.5] } },
    { id: LAYER.roadCasing, type: "line", source, filter: ["!", IS_PATH], layout, paint: {} },
    { id: LAYER.roads, type: "line", source, filter: ["!", IS_PATH], layout, paint: {} },
  ];
}

export function applyBoard(map: MapLibreMap, settings: Settings): void {
  const palette = BOARD_PALETTES[settings["baseMap.theme"]];
  const isEnabled = settings["board.enabled"];
  map.setLayoutProperty(LAYER.tiles, "visibility", visibility(isEnabled));
  map.setPaintProperty(LAYER.tiles, "fill-color", terrainColor(palette));
  if (!map.getLayer(LAYER.roads)) return;
  const showRoads = isEnabled && settings["board.roads"];
  map.setLayoutProperty(LAYER.roads, "visibility", visibility(showRoads));
  map.setLayoutProperty(LAYER.roadCasing, "visibility", visibility(showRoads));
  map.setLayoutProperty(LAYER.paths, "visibility", visibility(isEnabled && settings["board.paths"]));
  map.setPaintProperty(LAYER.roads, "line-color", ["case", IS_MAIN_ROAD, palette.mainRoad, palette.minorRoad]);
  map.setPaintProperty(LAYER.roadCasing, "line-color", palette.casing);
  map.setPaintProperty(LAYER.paths, "line-color", palette.path);
  for (const layerId of [LAYER.roads, LAYER.roadCasing, LAYER.paths]) {
    map.setPaintProperty(layerId, "line-opacity", roadOpacity(settings["board.roadOpacity"], settings["board.minorRoadsZoom"]));
  }
  const width = settings["board.roadWidth"];
  map.setPaintProperty(LAYER.roads, "line-width", roadWidth(width, 0));
  map.setPaintProperty(LAYER.roadCasing, "line-width", roadWidth(width, 1));
  map.setPaintProperty(LAYER.paths, "line-width", ["interpolate", ["linear"], ["zoom"], 13, width * 0.6, 17, width * 2]);
}

function roadOpacity(opacity: number, minorRoadsZoom: number): ExpressionSpecification {
  const onlyMainRoads: ExpressionSpecification = ["case", IS_MAIN_ROAD, opacity, 0];
  return ["interpolate", ["linear"], ["zoom"], minorRoadsZoom - ROAD_FADE_ZOOMS, onlyMainRoads, minorRoadsZoom, opacity];
}

function terrainColor(palette: BoardPalette): ExpressionSpecification {
  return [
    "match",
    ["get", "terrain"],
    "water",
    palette.water,
    "forest",
    palette.forest,
    "green",
    palette.green,
    "built",
    palette.built,
    palette.open,
  ];
}

function roadWidth(factor: number, casing: number): ExpressionSpecification {
  const byKind = (main: number, minor: number): ExpressionSpecification => [
    "case",
    IS_MAIN_ROAD,
    main * factor + casing,
    minor * factor + casing,
  ];
  return ["interpolate", ["linear"], ["zoom"], 11, byKind(0.8, 0.1), 14, byKind(2, 0.9), 17, byKind(6, 3.5)];
}

function visibility(isVisible: boolean): "visible" | "none" {
  return isVisible ? "visible" : "none";
}
