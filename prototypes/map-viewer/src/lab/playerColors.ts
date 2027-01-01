import { gridDisk } from "h3-js";
import { hexToOklch, hueDistance, normalizeHue, oklchToHex, type Oklch } from "./oklch.ts";
import { YOUR_PLAYER_ID, type Player } from "./scenario.ts";

export const PLAYER_PALETTES = ["pastel", "vivid", "candy", "cool"] as const;
export const BORDER_TONES = ["same", "darker", "lighter"] as const;

export type PlayerPalette = (typeof PLAYER_PALETTES)[number];
export type BorderTone = (typeof BORDER_TONES)[number];

export interface ColoredPlayer extends Player {
  color: string;
  borderColor: string;
  borderScale: number;
  opacity: number;
}

export interface PlayerColorOptions {
  palette: PlayerPalette;
  isYourColorFixed: boolean;
  yourColor: string;
  rivalColorCount: number;
  strength: number;
  brightness: number;
  hueShift: number;
  borderTone: BorderTone;
  rivalOpacity: number;
}

const PALETTE_COLORS: Readonly<Record<PlayerPalette, readonly string[]>> = {
  pastel: ["#f4a3a8", "#9cc3ef", "#9fdcc8", "#f8c99b", "#c6b3f5", "#f6e19a", "#a8e6a1", "#f5b0d3"],
  vivid: ["#ff5a1f", "#22b8f0", "#5ccb2b", "#ffcb1f", "#a06bff", "#ff6fb5", "#14c9a8", "#4f7dff", "#b4dc1e", "#e05cf0"],
  candy: ["#ff6b6b", "#6fd3ff", "#8fe388", "#ffd966", "#b79bff", "#ff9ed2", "#6fe3cf", "#8fb0ff", "#d3ec6a", "#eda0ff"],
  cool: ["#ff6a2b", "#38b6e8", "#35c79a", "#6c8cff", "#9a7bf5", "#7ccf5a", "#1fc4c4", "#4f9df5", "#b98af0", "#a9d84e"],
};

const GOLDEN_ANGLE_DEGREES = 137.508;
const MIN_HUE_GAP_TO_YOU = 24;
const BORDER_LIGHTNESS_STEP = 0.18;
const BORDER_LIGHTNESS_FACTOR: Readonly<Record<BorderTone, number>> = { same: 0, darker: -1, lighter: 1 };
const YOUR_BORDER_SCALE = 1.8;

export function playerPalette(options: PlayerColorOptions, colorCount: number): string[] {
  const swatches = PALETTE_COLORS[options.palette].map(hexToOklch);
  const yours = options.isYourColorFixed ? options.yourColor : tune(swatches[YOUR_PLAYER_ID] as Oklch, options);
  const yourHue = hexToOklch(yours).hue;
  const isFreeForRivals = ({ hue }: Oklch): boolean =>
    !options.isYourColorFixed || hueDistance(hue + options.hueShift, yourHue) >= MIN_HUE_GAP_TO_YOU;
  const colors = [yours];
  for (let index = 1; colors.length < colorCount; index++) {
    const swatch = swatches[index] ?? generatedSwatch(swatches, index);
    if (isFreeForRivals(swatch)) colors.push(tune(swatch, options));
  }
  return colors;
}

export function colorPlayers(
  players: readonly Player[],
  owners: ReadonlyMap<string, number>,
  options: PlayerColorOptions,
): ColoredPlayer[] {
  const rivals = Math.max(0, players.length - 1);
  const rivalColorCount = Math.min(rivals, options.rivalColorCount);
  const palette = playerPalette(options, rivalColorCount + 1);
  const slots = rivalColorCount < rivals ? separateNeighbours(owners, players.length, rivalColorCount) : undefined;
  return players.map((player) => {
    const color = palette[slots?.[player.id] ?? player.id] as string;
    const isHighlighted = options.isYourColorFixed && player.id === YOUR_PLAYER_ID;
    return {
      ...player,
      color,
      borderColor: borderOf(color, options.borderTone),
      borderScale: isHighlighted ? YOUR_BORDER_SCALE : 1,
      opacity: player.id === YOUR_PLAYER_ID ? 1 : options.rivalOpacity,
    };
  });
}

export function separateNeighbours(owners: ReadonlyMap<string, number>, playerCount: number, rivalColorCount: number): number[] {
  const sharedBorders = countSharedBorders(owners, playerCount);
  const slots: number[] = [YOUR_PLAYER_ID];
  for (let player = 1; player < playerCount; player++) {
    const conflicts = new Array<number>(rivalColorCount).fill(0);
    for (const [neighbour, length] of sharedBorders[player] ?? []) {
      const slot = slots[neighbour];
      if (slot) conflicts[slot - 1] = (conflicts[slot - 1] ?? 0) + length;
    }
    const preferred = (player - 1) % rivalColorCount;
    const order = conflicts.map((_, offset) => (preferred + offset) % rivalColorCount);
    slots[player] = order.reduce((best, slot) => ((conflicts[slot] ?? 0) < (conflicts[best] ?? 0) ? slot : best)) + 1;
  }
  return slots;
}

function countSharedBorders(owners: ReadonlyMap<string, number>, playerCount: number): Map<number, number>[] {
  const borders = Array.from({ length: playerCount }, () => new Map<number, number>());
  for (const [cell, owner] of owners) {
    for (const neighbour of gridDisk(cell, 1)) {
      const other = owners.get(neighbour);
      if (other === undefined || other === owner) continue;
      borders[owner]?.set(other, (borders[owner]?.get(other) ?? 0) + 1);
    }
  }
  return borders;
}

function generatedSwatch(swatches: readonly Oklch[], index: number): Oklch {
  const template = swatches[index % swatches.length] as Oklch;
  return { ...template, hue: normalizeHue(index * GOLDEN_ANGLE_DEGREES) };
}

function tune({ lightness, chroma, hue }: Oklch, { strength, brightness, hueShift }: PlayerColorOptions): string {
  return oklchToHex({ lightness: lightness + brightness, chroma: chroma * strength, hue: normalizeHue(hue + hueShift) });
}

function borderOf(color: string, tone: BorderTone): string {
  if (tone === "same") return color;
  const swatch = hexToOklch(color);
  return oklchToHex({ ...swatch, lightness: swatch.lightness + BORDER_LIGHTNESS_FACTOR[tone] * BORDER_LIGHTNESS_STEP });
}
