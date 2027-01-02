import type {
  ExpressionSpecification,
  LayerSpecification,
  StyleSpecification,
} from "maplibre-gl";
import type { ModeTheme } from "../../../shared/theme/types.ts";
import { collect } from "./features.ts";

export const SOURCES = {
  terrain: "terrain",
  roads: "roads",
  territory: "territory",
  strength: "strength",
  trade: "trade",
  places: "places",
  shipments: "shipments",
  track: "track",
  position: "position",
  selection: "selection",
} as const;
export type SourceName = (typeof SOURCES)[keyof typeof SOURCES];

export const TRADE_LAYER = "trade-fill";
export const PLACES_LAYER = "places";

export const STRENGTH_ZOOM = 14;

const OVERVIEW_FILL_SHARE = 0.75;
const DETAIL_FILL_SHARE = 0.35;
const MAP_FONT = "Lexend Variable";
const GLOW_OPACITY = 0.8;
const GLOW_BLUR_SHARE = 0.6;
const GLOW_SHARE: ExpressionSpecification = ["get", "glowShare"];
const TERRITORY_TILE_BUFFER = 256;
const STREETS_ZOOM = 14.5;
const PATHS_ZOOM = 15;
const FADE_ZOOMS = 0.6;
const LABELS_ZOOM = 14.5;
const IS_MAIN: ExpressionSpecification = ["==", ["get", "roadClass"], "main"];
const IS_PATH: ExpressionSpecification = ["==", ["get", "roadClass"], "path"];
const ROUND = { "line-cap": "round", "line-join": "round" } as const;

export function gameStyle(theme: ModeTheme): StyleSpecification {
  const sources: StyleSpecification["sources"] = {};
  for (const name of Object.values(SOURCES)) {
    sources[name] = {
      type: "geojson",
      data: collect([]),
      ...(name === SOURCES.territory ? { buffer: TERRITORY_TILE_BUFFER } : {}),
    };
  }
  return { version: 8, sources, layers: gameLayers(theme) };
}

export function gameLayers(theme: ModeTheme): LayerSpecification[] {
  return [
    ...groundLayers(theme),
    ...territoryLayers(theme),
    ...roadLayers(theme),
    ...tradeLayers(theme),
    ...runLayers(theme),
  ];
}

function groundLayers({ map: { ground } }: ModeTheme): LayerSpecification[] {
  return [
    { id: "background", type: "background", paint: { "background-color": ground.background } },
    {
      id: "terrain",
      type: "fill",
      source: SOURCES.terrain,
      paint: {
        "fill-color": [
          "match",
          ["get", "terrain"],
          "water",
          ground.water,
          "forest",
          ground.forest,
          "green",
          ground.green,
          "built",
          ground.built,
          ground.open,
        ],
      },
    },
  ];
}

function territoryLayers({ map }: ModeTheme): LayerSpecification[] {
  const glow = map.territory.glowWidth;
  const color: ExpressionSpecification = ["get", "color"];
  return [
    {
      id: "territory-fill",
      type: "fill",
      source: SOURCES.territory,
      paint: {
        "fill-color": color,
        "fill-opacity": [
          "interpolate",
          ["linear"],
          ["zoom"],
          STRENGTH_ZOOM - FADE_ZOOMS,
          ["*", OVERVIEW_FILL_SHARE, ["get", "fillOpacity"]],
          STRENGTH_ZOOM,
          ["*", DETAIL_FILL_SHARE, ["get", "fillOpacity"]],
        ],
      },
    },
    {
      id: "strength",
      type: "fill",
      source: SOURCES.strength,
      minzoom: STRENGTH_ZOOM - FADE_ZOOMS,
      paint: {
        "fill-color": color,
        "fill-opacity": [
          "interpolate",
          ["linear"],
          ["zoom"],
          STRENGTH_ZOOM - FADE_ZOOMS,
          0,
          STRENGTH_ZOOM,
          ["get", "opacity"],
        ],
      },
    },
    {
      id: "territory-glow",
      type: "line",
      source: SOURCES.territory,
      layout: { "line-join": "round" },
      paint: {
        "line-color": color,
        "line-opacity": ["*", GLOW_OPACITY, ["get", "fillOpacity"]],
        "line-width": byZoom(glow, GLOW_SHARE),
        "line-offset": byZoom(glow / 2, GLOW_SHARE),
        "line-blur": byZoom(glow * GLOW_BLUR_SHARE, GLOW_SHARE),
      },
    },
    {
      id: "territory-border",
      type: "line",
      source: SOURCES.territory,
      layout: { "line-join": "round" },
      paint: {
        "line-color": color,
        "line-width": ["interpolate", ["linear"], ["zoom"], 11, borderWidth(0.5), 15, borderWidth(1)],
      },
    },
  ];
}

function roadLayers({ ui, map: { ground } }: ModeTheme): LayerSpecification[] {
  const source = SOURCES.roads;
  const width = ground.roadWidth;
  return [
    {
      id: "paths",
      type: "line",
      source,
      minzoom: PATHS_ZOOM - FADE_ZOOMS,
      filter: IS_PATH,
      layout: ROUND,
      paint: {
        "line-color": ground.pathColor,
        "line-width": ["interpolate", ["linear"], ["zoom"], 14, width * 0.6, 17, width * 1.8],
        "line-dasharray": [1.5, 1.8],
        "line-opacity": ["interpolate", ["linear"], ["zoom"], PATHS_ZOOM - FADE_ZOOMS, 0, PATHS_ZOOM, 1],
      },
    },
    {
      id: "roads",
      type: "line",
      source,
      filter: ["!", IS_PATH],
      layout: ROUND,
      paint: {
        "line-color": ground.roadColor,
        "line-width": [
          "interpolate",
          ["exponential", 1.4],
          ["zoom"],
          10,
          roadWidth(width, 0.6, 0),
          14,
          roadWidth(width, 2, 0.8),
          17,
          roadWidth(width, 7, 4),
        ],
        "line-opacity": [
          "interpolate",
          ["linear"],
          ["zoom"],
          STREETS_ZOOM - 1.5,
          ["case", IS_MAIN, 1, 0],
          STREETS_ZOOM,
          1,
        ],
      },
    },
    {
      id: "street-names",
      type: "symbol",
      source,
      minzoom: LABELS_ZOOM,
      filter: ["all", ["!=", ["get", "name"], ""], ["any", IS_MAIN, ["!", IS_PATH]]],
      layout: {
        "symbol-placement": "line",
        "symbol-spacing": 320,
        "text-field": ["get", "name"],
        "text-font": [MAP_FONT],
        "text-size": ["interpolate", ["linear"], ["zoom"], LABELS_ZOOM, 10, 17, 13],
        "text-max-angle": 30,
      },
      paint: {
        "text-color": ui.text,
        "text-halo-color": ground.roadColor,
        "text-halo-width": 1.6,
        "text-opacity": 0.85,
      },
    },
  ];
}

function tradeLayers({ map: { trade } }: ModeTheme): LayerSpecification[] {
  return [
    {
      id: "trade-outline",
      type: "line",
      source: SOURCES.trade,
      paint: {
        "line-color": trade.outline,
        "line-width": ["interpolate", ["linear"], ["zoom"], 12, 1, 15, 3.5],
      },
    },
    {
      id: TRADE_LAYER,
      type: "fill",
      source: SOURCES.trade,
      paint: { "fill-color": trade.color },
    },
    {
      id: "shipments",
      type: "symbol",
      source: SOURCES.shipments,
      layout: {
        "icon-image": "goods",
        "icon-allow-overlap": true,
        "icon-ignore-placement": true,
        "icon-size": ["interpolate", ["linear"], ["zoom"], 11, 0.6, 15, 1],
      },
    },
  ];
}

function runLayers({ ui, map }: ModeTheme): LayerSpecification[] {
  return [
    {
      id: "selection",
      type: "line",
      source: SOURCES.selection,
      layout: ROUND,
      paint: { "line-color": ui.text, "line-width": 3 },
    },
    {
      id: PLACES_LAYER,
      type: "symbol",
      source: SOURCES.places,
      layout: {
        "icon-image": ["get", "icon"],
        "icon-size": ["interpolate", ["linear"], ["zoom"], 11, 0.6, 15, 1.15],
        "icon-allow-overlap": ["step", ["zoom"], false, 13, true],
        "symbol-sort-key": ["get", "order"],
      },
    },
    {
      id: "track-casing",
      type: "line",
      source: SOURCES.track,
      layout: ROUND,
      paint: { "line-color": ui.surface, "line-width": 9 },
    },
    {
      id: "track",
      type: "line",
      source: SOURCES.track,
      layout: ROUND,
      paint: { "line-color": ui.accent, "line-width": 5 },
    },
    {
      id: "position-halo",
      type: "circle",
      source: SOURCES.position,
      paint: { "circle-radius": 20, "circle-color": ui.accent, "circle-opacity": 0.22 },
    },
    {
      id: "position",
      type: "circle",
      source: SOURCES.position,
      paint: {
        "circle-radius": 7,
        "circle-color": map.you.color,
        "circle-stroke-color": ui.surface,
        "circle-stroke-width": 3,
      },
    },
  ];
}

function borderWidth(factor: number): ExpressionSpecification {
  return ["*", ["get", "borderWidth"], factor];
}

function roadWidth(factor: number, main: number, street: number): ExpressionSpecification {
  return ["case", IS_MAIN, main * factor, street * factor];
}

function byZoom(width: number, share: ExpressionSpecification | 1 = 1): ExpressionSpecification {
  const scaled = (size: number): ExpressionSpecification => ["*", size, share];
  return [
    "interpolate",
    ["exponential", 2],
    ["zoom"],
    11,
    scaled(width / 4),
    14,
    scaled(width),
    17,
    scaled(width * 3),
  ];
}
