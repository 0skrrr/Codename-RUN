import type { BASE_MAP_THEMES } from "../basemapPalettes.ts";
import type { BorderTone, PlayerPalette } from "./playerColors.ts";

export const VIEW_MODES = ["flat", "extruded"] as const;
export const TERRITORY_STYLES = ["fill", "outline", "fillOutline", "glow"] as const;
export const TERRITORY_BORDERS = ["perHex", "merged"] as const;
export const RUN_STYLES = ["line", "hexes", "both"] as const;
export const SIMPLIFY_RULES = ["mostOfClaimed", "majorityOfArea", "leaderOfMostlyClaimed"] as const;
export const TRADE_STYLES = ["line", "hexChain", "both"] as const;
export const TRADE_WIDTH_MODES = ["fixed", "bandwidth"] as const;
export const TRADE_COLOR_MODES = ["fixed", "bandwidth"] as const;

export interface Settings {
  "view.mode": (typeof VIEW_MODES)[number];
  "view.pitch": number;
  "baseMap.theme": (typeof BASE_MAP_THEMES)[number];
  "baseMap.opacity": number;
  "baseMap.extrudeBuildings": boolean;
  "baseMap.buildingHeight": number;
  "board.enabled": boolean;
  "board.roads": boolean;
  "board.paths": boolean;
  "board.roadWidth": number;
  "board.roadOpacity": number;
  "board.minorRoadsZoom": number;
  "board.tileScale": number;
  "board.tileRounding": number;
  "hexGrid.enabled": boolean;
  "hexGrid.resolution": number;
  "hexGrid.lineColor": string;
  "hexGrid.lineWidth": number;
  "hexGrid.lineOpacity": number;
  "territory.enabled": boolean;
  "territory.style": (typeof TERRITORY_STYLES)[number];
  "territory.border": (typeof TERRITORY_BORDERS)[number];
  "territory.fillOpacity": number;
  "territory.outlineWidth": number;
  "territory.glowWidth": number;
  "territory.smoothing": number;
  "territory.growth": number;
  "territory.height": number;
  "territory.heightByPlayer": boolean;
  "colors.palette": PlayerPalette;
  "colors.highlightYou": boolean;
  "colors.yourColor": string;
  "colors.rivalCount": number;
  "colors.strength": number;
  "colors.brightness": number;
  "colors.hueShift": number;
  "colors.borderTone": BorderTone;
  "colors.rivalOpacity": number;
  "simplify.enabled": boolean;
  "simplify.minHexPixels": number;
  "simplify.rule": (typeof SIMPLIFY_RULES)[number];
  "simplify.minShare": number;
  "simplify.fadeByShare": boolean;
  "simplify.gridFollows": boolean;
  "runs.enabled": boolean;
  "runs.style": (typeof RUN_STYLES)[number];
  "runs.lineWidth": number;
  "runs.opacity": number;
  "runs.dashed": boolean;
  "tradeRoutes.enabled": boolean;
  "tradeRoutes.style": (typeof TRADE_STYLES)[number];
  "tradeRoutes.hexFollowsGrid": boolean;
  "tradeRoutes.hexResolution": number;
  "tradeRoutes.opacity": number;
  "tradeRoutes.othersOpacity": number;
  "tradeRoutes.hexScale": number;
  "tradeRoutes.hexRounding": number;
  "tradeRoutes.widthMode": (typeof TRADE_WIDTH_MODES)[number];
  "tradeRoutes.minWidth": number;
  "tradeRoutes.maxWidth": number;
  "tradeRoutes.colorMode": (typeof TRADE_COLOR_MODES)[number];
  "tradeRoutes.color": string;
  "tradeRoutes.lowBandwidthColor": string;
  "tradeRoutes.highBandwidthColor": string;
  "tradeRoutes.outlineColor": string;
  "tradeRoutes.maxHeight": number;
  "tradeRoutes.packets": boolean;
  "tradeRoutes.packetSpeed": number;
  "tradeRoutes.packetSize": number;
  "scenario.seed": number;
  "scenario.players": number;
  "scenario.runsPerPlayer": number;
  "scenario.runLengthKm": number;
  "scenario.tradeRoutes": number;
  "scenario.bandwidthVariation": number;
  "scenario.areaKm": number;
  "scenario.fillPercent": number;
  "scenario.minIslandHexes": number;
  "scenario.centerLongitude": number;
  "scenario.centerLatitude": number;
}

export type SettingKey = keyof Settings;

export const ZLIN_CITY_CENTER = { longitude: 17.6667, latitude: 49.2265 } as const;

export const DEFAULT_SETTINGS: Readonly<Settings> = {
  "view.mode": "flat",
  "view.pitch": 0,
  "baseMap.theme": "night",
  "baseMap.opacity": 1,
  "baseMap.extrudeBuildings": false,
  "baseMap.buildingHeight": 12,
  "board.enabled": false,
  "board.roads": true,
  "board.paths": true,
  "board.roadWidth": 1,
  "board.roadOpacity": 0.8,
  "board.minorRoadsZoom": 11,
  "board.tileScale": 1,
  "board.tileRounding": 0,
  "hexGrid.enabled": true,
  "hexGrid.resolution": 11,
  "hexGrid.lineColor": "#5b5b5b",
  "hexGrid.lineWidth": 0.6,
  "hexGrid.lineOpacity": 0.35,
  "territory.enabled": true,
  "territory.style": "fillOutline",
  "territory.border": "merged",
  "territory.fillOpacity": 0.45,
  "territory.outlineWidth": 2,
  "territory.glowWidth": 14,
  "territory.smoothing": 0,
  "territory.growth": 1,
  "territory.height": 30,
  "territory.heightByPlayer": false,
  "colors.palette": "pastel",
  "colors.highlightYou": false,
  "colors.yourColor": "#ff5a1f",
  "colors.rivalCount": 200,
  "colors.strength": 1,
  "colors.brightness": 0,
  "colors.hueShift": 0,
  "colors.borderTone": "same",
  "colors.rivalOpacity": 1,
  "simplify.enabled": true,
  "simplify.minHexPixels": 14,
  "simplify.rule": "majorityOfArea",
  "simplify.minShare": 0,
  "simplify.fadeByShare": true,
  "simplify.gridFollows": true,
  "runs.enabled": true,
  "runs.style": "line",
  "runs.lineWidth": 3,
  "runs.opacity": 0.9,
  "runs.dashed": false,
  "tradeRoutes.enabled": true,
  "tradeRoutes.style": "line",
  "tradeRoutes.hexFollowsGrid": true,
  "tradeRoutes.hexResolution": 11,
  "tradeRoutes.opacity": 0.6,
  "tradeRoutes.othersOpacity": 1,
  "tradeRoutes.hexScale": 1,
  "tradeRoutes.hexRounding": 0,
  "tradeRoutes.widthMode": "bandwidth",
  "tradeRoutes.minWidth": 2,
  "tradeRoutes.maxWidth": 12,
  "tradeRoutes.colorMode": "bandwidth",
  "tradeRoutes.color": "#2b2d42",
  "tradeRoutes.lowBandwidthColor": "#8ecae6",
  "tradeRoutes.highBandwidthColor": "#d62828",
  "tradeRoutes.outlineColor": "#10141b",
  "tradeRoutes.maxHeight": 80,
  "tradeRoutes.packets": true,
  "tradeRoutes.packetSpeed": 1,
  "tradeRoutes.packetSize": 4,
  "scenario.seed": 7,
  "scenario.players": 4,
  "scenario.runsPerPlayer": 4,
  "scenario.runLengthKm": 5,
  "scenario.tradeRoutes": 3,
  "scenario.bandwidthVariation": 70,
  "scenario.areaKm": 3,
  "scenario.fillPercent": 0,
  "scenario.minIslandHexes": 0,
  "scenario.centerLongitude": ZLIN_CITY_CENTER.longitude,
  "scenario.centerLatitude": ZLIN_CITY_CENTER.latitude,
};
