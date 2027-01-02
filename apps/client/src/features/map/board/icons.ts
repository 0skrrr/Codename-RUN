import type { Map as MapLibreMap } from "maplibre-gl";
import type { ModeTheme } from "../../../shared/theme/types.ts";

const ICON_PIXELS = 72;
const PIXEL_RATIO = 3;
const HEX_PATH =
  "M12 1.2 20.6 6.1a1.6 1.6 0 0 1 .8 1.4v9a1.6 1.6 0 0 1-.8 1.4L12 22.8 3.4 17.9a1.6 1.6 0 0 1-.8-1.4v-9a1.6 1.6 0 0 1 .8-1.4Z";
const VIEW_SIZE = 24;
const SYMBOLS = {
  base: "M12 6.2 17.4 11v6.2h-3.6v-3.6h-3.6v3.6H6.6V11Z",
  point: "M8 6.2h1.4v.9h7.2l-1.8 2.7 1.8 2.7H9.4v5.3H8Z",
  goods: "M12 6.4 17 9v6l-5 2.6L7 15V9Zm0 1.7L9.4 9.5 12 10.8l2.6-1.3Z",
} as const;

type SymbolName = keyof typeof SYMBOLS;

export type IconName =
  | "base-me"
  | "base-rival"
  | "point-me"
  | "point-rival"
  | "point-free"
  | "goods";

export function addIcons(map: MapLibreMap, { ui, map: theme }: ModeTheme): void {
  const icons: Record<IconName, ImageData> = {
    "base-me": drawIcon("base", theme.you.color, theme.trade.color, ui.surface),
    "base-rival": drawIcon("base", ui.surface, ui.mutedText, ui.mutedText),
    "point-me": drawIcon("point", theme.you.color, theme.trade.color, ui.surface),
    "point-rival": drawIcon("point", ui.surface, ui.mutedText, ui.mutedText),
    "point-free": drawIcon("point", ui.surface, ui.accent, ui.accent),
    goods: drawIcon("goods", theme.trade.color, theme.trade.outline, theme.trade.outline),
  };
  for (const [name, image] of Object.entries(icons)) {
    if (map.hasImage(name)) map.updateImage(name, image);
    else map.addImage(name, image, { pixelRatio: PIXEL_RATIO });
  }
}

function drawIcon(symbol: SymbolName, fill: string, border: string, mark: string): ImageData {
  const canvas = document.createElement("canvas");
  canvas.width = ICON_PIXELS;
  canvas.height = ICON_PIXELS;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("No canvas for map icons");
  context.scale(ICON_PIXELS / VIEW_SIZE, ICON_PIXELS / VIEW_SIZE);
  const hex = new Path2D(HEX_PATH);
  context.fillStyle = fill;
  context.fill(hex);
  context.lineWidth = 1.6;
  context.strokeStyle = border;
  context.stroke(hex);
  context.fillStyle = mark;
  context.fill(new Path2D(SYMBOLS[symbol]), "evenodd");
  return context.getImageData(0, 0, ICON_PIXELS, ICON_PIXELS);
}
