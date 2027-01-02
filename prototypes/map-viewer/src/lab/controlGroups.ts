import { BASE_MAP_THEMES } from "../basemapPalettes.ts";
import { BORDER_TONES, PLAYER_PALETTES } from "./playerColors.ts";
import {
  RUN_STYLES,
  SIMPLIFY_RULES,
  TERRITORY_BORDERS,
  TERRITORY_STYLES,
  TRADE_COLOR_MODES,
  TRADE_STYLES,
  TRADE_WIDTH_MODES,
  VIEW_MODES,
  type SettingKey,
} from "./settingsSchema.ts";

export type Control =
  | { key: SettingKey; kind: "toggle" }
  | { key: SettingKey; kind: "range"; min: number; max: number; step: number; unit?: string }
  | { key: SettingKey; kind: "color" }
  | { key: SettingKey; kind: "choice"; options: readonly string[] };

export interface ControlGroup {
  id: string;
  controls: readonly Control[];
}

export const CONTROL_GROUPS: readonly ControlGroup[] = [
  {
    id: "view",
    controls: [
      { key: "view.mode", kind: "choice", options: VIEW_MODES },
      { key: "view.pitch", kind: "range", min: 0, max: 70, step: 1, unit: "°" },
    ],
  },
  {
    id: "baseMap",
    controls: [
      { key: "baseMap.theme", kind: "choice", options: BASE_MAP_THEMES },
      { key: "baseMap.opacity", kind: "range", min: 0, max: 1, step: 0.05 },
      { key: "baseMap.extrudeBuildings", kind: "toggle" },
      { key: "baseMap.buildingHeight", kind: "range", min: 2, max: 60, step: 1, unit: "m" },
    ],
  },
  {
    id: "board",
    controls: [
      { key: "board.enabled", kind: "toggle" },
      { key: "board.roads", kind: "toggle" },
      { key: "board.paths", kind: "toggle" },
      { key: "board.roadWidth", kind: "range", min: 0.5, max: 3, step: 0.1, unit: "×" },
      { key: "board.roadOpacity", kind: "range", min: 0, max: 1, step: 0.05 },
      { key: "board.minorRoadsZoom", kind: "range", min: 11, max: 18, step: 0.5 },
      { key: "board.tileScale", kind: "range", min: 0.6, max: 1, step: 0.01, unit: "×" },
      { key: "board.tileRounding", kind: "range", min: 0, max: 1, step: 0.05 },
    ],
  },
  {
    id: "hexGrid",
    controls: [
      { key: "hexGrid.enabled", kind: "toggle" },
      { key: "hexGrid.resolution", kind: "range", min: 7, max: 13, step: 1 },
      { key: "hexGrid.lineColor", kind: "color" },
      { key: "hexGrid.lineWidth", kind: "range", min: 0.2, max: 4, step: 0.1, unit: "px" },
      { key: "hexGrid.lineOpacity", kind: "range", min: 0, max: 1, step: 0.05 },
    ],
  },
  {
    id: "territory",
    controls: [
      { key: "territory.enabled", kind: "toggle" },
      { key: "territory.style", kind: "choice", options: TERRITORY_STYLES },
      { key: "territory.border", kind: "choice", options: TERRITORY_BORDERS },
      { key: "territory.fillOpacity", kind: "range", min: 0, max: 1, step: 0.05 },
      { key: "territory.outlineWidth", kind: "range", min: 0, max: 8, step: 0.5, unit: "px" },
      { key: "territory.glowWidth", kind: "range", min: 0, max: 40, step: 1, unit: "px" },
      { key: "territory.smoothing", kind: "range", min: 0, max: 3, step: 1 },
      { key: "territory.growth", kind: "range", min: 0, max: 4, step: 1 },
      { key: "territory.height", kind: "range", min: 0, max: 300, step: 5, unit: "m" },
      { key: "territory.heightByPlayer", kind: "toggle" },
    ],
  },
  {
    id: "colors",
    controls: [
      { key: "colors.palette", kind: "choice", options: PLAYER_PALETTES },
      { key: "colors.highlightYou", kind: "toggle" },
      { key: "colors.yourColor", kind: "color" },
      { key: "colors.rivalCount", kind: "range", min: 3, max: 200, step: 1 },
      { key: "colors.strength", kind: "range", min: 0, max: 2, step: 0.05, unit: "×" },
      { key: "colors.brightness", kind: "range", min: -0.3, max: 0.3, step: 0.01 },
      { key: "colors.hueShift", kind: "range", min: 0, max: 359, step: 1, unit: "°" },
      { key: "colors.borderTone", kind: "choice", options: BORDER_TONES },
      { key: "colors.rivalOpacity", kind: "range", min: 0, max: 1, step: 0.05 },
    ],
  },
  {
    id: "simplify",
    controls: [
      { key: "simplify.enabled", kind: "toggle" },
      { key: "simplify.minHexPixels", kind: "range", min: 4, max: 60, step: 1, unit: "px" },
      { key: "simplify.rule", kind: "choice", options: SIMPLIFY_RULES },
      { key: "simplify.minShare", kind: "range", min: 0, max: 0.9, step: 0.05 },
      { key: "simplify.fadeByShare", kind: "toggle" },
      { key: "simplify.gridFollows", kind: "toggle" },
    ],
  },
  {
    id: "runs",
    controls: [
      { key: "runs.enabled", kind: "toggle" },
      { key: "runs.style", kind: "choice", options: RUN_STYLES },
      { key: "runs.lineWidth", kind: "range", min: 0.5, max: 10, step: 0.5, unit: "px" },
      { key: "runs.opacity", kind: "range", min: 0, max: 1, step: 0.05 },
      { key: "runs.dashed", kind: "toggle" },
    ],
  },
  {
    id: "tradeRoutes",
    controls: [
      { key: "tradeRoutes.enabled", kind: "toggle" },
      { key: "tradeRoutes.style", kind: "choice", options: TRADE_STYLES },
      { key: "tradeRoutes.hexFollowsGrid", kind: "toggle" },
      { key: "tradeRoutes.hexResolution", kind: "range", min: 7, max: 13, step: 1 },
      { key: "tradeRoutes.opacity", kind: "range", min: 0, max: 1, step: 0.05 },
      { key: "tradeRoutes.othersOpacity", kind: "range", min: 0, max: 1, step: 0.05 },
      { key: "tradeRoutes.hexScale", kind: "range", min: 0.2, max: 1, step: 0.05, unit: "×" },
      { key: "tradeRoutes.hexRounding", kind: "range", min: 0, max: 1, step: 0.05 },
      { key: "tradeRoutes.widthMode", kind: "choice", options: TRADE_WIDTH_MODES },
      { key: "tradeRoutes.minWidth", kind: "range", min: 0.5, max: 20, step: 0.5, unit: "px" },
      { key: "tradeRoutes.maxWidth", kind: "range", min: 1, max: 40, step: 0.5, unit: "px" },
      { key: "tradeRoutes.colorMode", kind: "choice", options: TRADE_COLOR_MODES },
      { key: "tradeRoutes.color", kind: "color" },
      { key: "tradeRoutes.lowBandwidthColor", kind: "color" },
      { key: "tradeRoutes.highBandwidthColor", kind: "color" },
      { key: "tradeRoutes.outlineColor", kind: "color" },
      { key: "tradeRoutes.maxHeight", kind: "range", min: 0, max: 400, step: 5, unit: "m" },
      { key: "tradeRoutes.packets", kind: "toggle" },
      { key: "tradeRoutes.packetSpeed", kind: "range", min: 0.1, max: 5, step: 0.1, unit: "×" },
      { key: "tradeRoutes.packetSize", kind: "range", min: 1, max: 12, step: 0.5, unit: "px" },
    ],
  },
  {
    id: "scenario",
    controls: [
      { key: "scenario.seed", kind: "range", min: 1, max: 999, step: 1 },
      { key: "scenario.players", kind: "range", min: 1, max: 200, step: 1 },
      { key: "scenario.runsPerPlayer", kind: "range", min: 1, max: 12, step: 1 },
      { key: "scenario.runLengthKm", kind: "range", min: 1, max: 20, step: 0.5, unit: "km" },
      { key: "scenario.tradeRoutes", kind: "range", min: 0, max: 60, step: 1 },
      { key: "scenario.bandwidthVariation", kind: "range", min: 0, max: 100, step: 5, unit: "%" },
      { key: "scenario.areaKm", kind: "range", min: 0.5, max: 25, step: 0.5, unit: "km" },
      { key: "scenario.fillPercent", kind: "range", min: 0, max: 100, step: 5, unit: "%" },
      { key: "scenario.minIslandHexes", kind: "range", min: 0, max: 300, step: 5 },
    ],
  },
];
