import type { Map as MapLibreMap } from "maplibre-gl";
import type { Resource } from "./scenario.ts";

type PixelGrid = readonly string[];
type Palette = Readonly<Record<string, string>>;

const GRID_SIZE = 8;
const PIXEL_SCALE = 2;
const ICON_SIZE = GRID_SIZE * PIXEL_SCALE;
const CHANNELS = 4;
const OPAQUE = 255;
const TRANSPARENT = ".";

export const RESOURCE_ICON_PIXELS = ICON_SIZE;

const ICONS: Readonly<Record<Resource, { grid: PixelGrid; palette: Palette }>> = {
  wood: {
    grid: ["..kkkk..", ".kbbbbk.", "kbllllbk", "kblddlbk", "kblddlbk", "kbllllbk", ".kbbbbk.", "..kkkk.."],
    palette: { k: "#3b2414", b: "#6b4226", l: "#c8a165", d: "#8a6237" },
  },
  stone: {
    grid: ["kkkkkkkk", "kggglggk", "kgdggggk", "kggggdgk", "klgggggk", "kggdgglk", "kgggggdk", "kkkkkkkk"],
    palette: { k: "#3d3d3d", g: "#8c8c8c", l: "#b5b5b5", d: "#6a6a6a" },
  },
  iron: {
    grid: ["........", "........", "..kkkkk.", ".kwllllk", "kwllllsk", "kssssssk", ".kkkkkk.", "........"],
    palette: { k: "#2f3437", w: "#ffffff", l: "#d8dde0", s: "#9aa3a8" },
  },
  gold: {
    grid: ["........", "...kk...", "..kyyk..", ".kywyyk.", ".kyyyok.", "..kyok..", "...kk...", "........"],
    palette: { k: "#6b4a00", y: "#f5c518", w: "#fff6b0", o: "#c98f00" },
  },
  food: {
    grid: ["....g...", "...gk...", "..rrkrr.", ".rwrrrrk", ".rrrrrrk", ".rrrrrdk", "..rrddk.", "...kkk.."],
    palette: { k: "#4a0d0d", g: "#3c9a32", r: "#d8312c", w: "#ff9d8a", d: "#9e1f1b" },
  },
};

export function addResourceIcons(map: MapLibreMap): void {
  for (const [resource, icon] of Object.entries(ICONS)) {
    if (map.hasImage(resource)) continue;
    map.addImage(resource, { width: ICON_SIZE, height: ICON_SIZE, data: rasterize(icon.grid, icon.palette) });
  }
}

export function rasterize(grid: PixelGrid, palette: Palette): Uint8Array {
  const data = new Uint8Array(ICON_SIZE * ICON_SIZE * CHANNELS);
  for (let y = 0; y < ICON_SIZE; y++) {
    for (let x = 0; x < ICON_SIZE; x++) {
      const symbol = grid[Math.floor(y / PIXEL_SCALE)]?.[Math.floor(x / PIXEL_SCALE)] ?? TRANSPARENT;
      const color = palette[symbol];
      if (!color) continue;
      data.set([...hexToRgb(color), OPAQUE], (y * ICON_SIZE + x) * CHANNELS);
    }
  }
  return data;
}

function hexToRgb(color: string): [number, number, number] {
  const value = Number.parseInt(color.slice(1), 16);
  return [(value >> 16) & OPAQUE, (value >> 8) & OPAQUE, value & OPAQUE];
}
