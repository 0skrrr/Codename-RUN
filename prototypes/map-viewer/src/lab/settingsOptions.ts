import type { PlayerColorOptions } from "./playerColors.ts";
import type { Settings } from "./settings.ts";
import { FULL_TILE, type TileShape } from "./shapes.ts";

export function tileShape(settings: Settings): TileShape {
  if (!settings["board.enabled"]) return FULL_TILE;
  return { scale: settings["board.tileScale"], rounding: settings["board.tileRounding"] };
}

export function playerColorOptions(settings: Settings): PlayerColorOptions {
  return {
    palette: settings["colors.palette"],
    isYourColorFixed: settings["colors.highlightYou"],
    yourColor: settings["colors.yourColor"],
    rivalColorCount: settings["colors.rivalCount"],
    strength: settings["colors.strength"],
    brightness: settings["colors.brightness"],
    hueShift: settings["colors.hueShift"],
    borderTone: settings["colors.borderTone"],
    rivalOpacity: settings["colors.rivalOpacity"],
  };
}
