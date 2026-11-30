import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { RESOURCE_ICON_PIXELS, rasterize } from "../src/lab/resourceIcons.ts";

const CHANNELS = 4;

describe("rasterize", () => {
  it("scales each grid cell into a block of opaque pixels and leaves dots transparent", () => {
    const grid = ["r.......", ...Array.from({ length: 7 }, () => "........")];
    const data = rasterize(grid, { r: "#ff0000" });

    assert.equal(data.length, RESOURCE_ICON_PIXELS * RESOURCE_ICON_PIXELS * CHANNELS);
    assert.deepEqual([...data.slice(0, CHANNELS)], [255, 0, 0, 255]);
    assert.deepEqual([...data.slice((RESOURCE_ICON_PIXELS + 1) * CHANNELS, (RESOURCE_ICON_PIXELS + 2) * CHANNELS)], [255, 0, 0, 255]);
    assert.deepEqual([...data.slice(2 * CHANNELS, 3 * CHANNELS)], [0, 0, 0, 0]);
  });
});
