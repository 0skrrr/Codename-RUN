import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { gridDisk, latLngToCell } from "h3-js";
import { hexToOklch, hueDistance, oklchToHex } from "../src/lab/oklch.ts";
import { colorPlayers, PLAYER_PALETTES, playerPalette, separateNeighbours, type PlayerColorOptions } from "../src/lab/playerColors.ts";

const OPTIONS: PlayerColorOptions = {
  palette: "pastel",
  isYourColorFixed: false,
  yourColor: "#ff5a1f",
  rivalColorCount: 200,
  strength: 1,
  brightness: 0,
  hueShift: 0,
  borderTone: "same",
  rivalOpacity: 1,
};
const PLAYERS = Array.from({ length: 8 }, (_, id) => ({ id, heightFactor: 1 }));
const CENTER = latLngToCell(49.2265, 17.6667, 11);

describe("oklch", () => {
  it("converts a colour there and back", () => {
    for (const color of ["#ff5a1f", "#22b8f0", "#10141b", "#ffffff", "#808080"]) assert.equal(oklchToHex(hexToOklch(color)), color);
  });

  it("softens colours a screen cannot show instead of breaking them", () => {
    assert.match(oklchToHex({ lightness: 0.7, chroma: 2, hue: 140 }), /^#[0-9a-f]{6}$/);
  });
});

describe("playerPalette", () => {
  it("gives 200 players 200 different colours in every palette", () => {
    for (const palette of PLAYER_PALETTES) assert.equal(new Set(playerPalette({ ...OPTIONS, palette }, 200)).size, 200, palette);
  });

  it("keeps rivals away from your own colour, also after turning the wheel", () => {
    for (const hueShift of [0, 90, 200]) {
      const [yours, ...rivals] = playerPalette({ ...OPTIONS, palette: "vivid", isYourColorFixed: true, hueShift }, 30);
      const yourHue = hexToOklch(yours as string).hue;

      assert.equal(yours, OPTIONS.yourColor);
      assert.ok(rivals.every((color) => hueDistance(hexToOklch(color).hue, yourHue) >= 23));
    }
  });

  it("finishes with grey colours", () => {
    for (const yourColor of ["#ff5a1f", "#ffcb1f", "#22b8f0", "#808080"]) {
      assert.equal(playerPalette({ ...OPTIONS, isYourColorFixed: true, strength: 0, yourColor }, 30).length, 30);
    }
  });
});

describe("colorPlayers", () => {
  const owners = new Map(gridDisk(CENTER, 1).map((cell, index) => [cell, index]));

  it("gives touching rivals different colours when there are few colours", () => {
    const slots = separateNeighbours(owners, 7, 3);
    for (const [cell, owner] of owners) {
      for (const neighbour of gridDisk(cell, 1)) {
        const other = owners.get(neighbour);
        if (other !== undefined && other !== owner) assert.notEqual(slots[owner], slots[other]);
      }
    }
  });

  it("uses no more rival colours than asked for", () => {
    const players = colorPlayers(PLAYERS, owners, { ...OPTIONS, rivalColorCount: 3 });

    assert.ok(new Set(players.slice(1).map((player) => player.color)).size <= 3);
  });

  it("fades rivals but never you", () => {
    const [you, ...rivals] = colorPlayers(PLAYERS, owners, { ...OPTIONS, rivalOpacity: 0.4 });

    assert.equal(you?.opacity, 1);
    assert.ok(rivals.every((rival) => rival.opacity === 0.4));
  });

  it("marks your area with a thicker border, not only with colour", () => {
    const [you, rival] = colorPlayers(PLAYERS, owners, { ...OPTIONS, isYourColorFixed: true });

    assert.ok((you?.borderScale ?? 0) > (rival?.borderScale ?? 0));
  });
});
