import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { cellToChildren, cellsToMultiPolygon, cellToParent, gridDisk, latLngToCell } from "h3-js";
import { assignColorSlots } from "../src/features/map/board/ownerColors.ts";
import { territoryOutline } from "../src/features/map/board/outline.ts";
import { boundsAround, padded, readableResolution } from "../src/features/map/board/resolution.ts";
import { cellsByOwner } from "../src/features/map/board/territory.ts";
import { shipmentPosition } from "../src/features/map/board/trade.ts";
import { territoryBox } from "../src/features/map/screen/territoryBox.ts";
import type { LngLat } from "../src/features/map/types.ts";
import type { PublicPlayer, Territory, TradeRoute } from "../src/shared/api/types.ts";

const HOME = latLngToCell(49.2265, 17.6667, 11);

function player(number: number, isMe = false): PublicPlayer {
  return { playerId: String(number), number, name: null, isMe };
}

function territory(...owners: [PublicPlayer, string[]][]): Territory {
  return {
    resolution: 11,
    owners: owners.map(([owner, cells]) => ({ owner, hexes: cells.map((cell) => [cell, 100]) })),
  };
}

describe("game map", () => {
  it("asks for single hexes only when the view is small enough for the server", () => {
    assert.equal(territoryBox([17.6, 49.2, 17.7, 49.25]).resolution, 11);
    assert.equal(territoryBox([17.4, 49.1, 17.9, 49.3]).resolution, 9);
    assert.equal(territoryBox([10, 45, 18, 50]).resolution, 7);
    const { bounds } = territoryBox([-60, 0, 60, 60]);
    assert.ok(bounds[2] - bounds[0] <= 20 && bounds[3] - bounds[1] <= 20);
  });

  it("gives a mostly claimed big hex to the player with the most land in it", () => {
    const parent = cellToParent(HOME, 10);
    const cells = cellToChildren(parent, 11);
    const owners = territory([player(1, true), cells.slice(0, 2)], [player(2), cells.slice(2, 5)]);

    const shown = [...cellsByOwner(owners, 10)].map(([{ owner }, big]) => [owner.number, big]);

    assert.deepEqual(shown, [[2, [parent]]]);
  });

  it("keeps the colours of rivals while the map moves", () => {
    const before = assignColorSlots(territory([player(2), [HOME]], [player(3), [HOME]]), 6);
    const after = assignColorSlots(territory([player(3), [HOME]], [player(4), [HOME]]), 6, before);

    assert.equal(after.get(3), before.get(3));
    assert.notEqual(after.get(4), after.get(3));
  });

  it("moves a shipment along its route with time", () => {
    const cells = gridDisk(HOME, 1);
    const hexes = cells.map((cell): [string, number] => [cell, 50]);
    const route: TradeRoute = {
      routeId: "r",
      destination: { type: "base", owner: player(2) },
      lengthMeters: 100,
      hexes,
      capacityPerDay: 50,
      freeCapacityToday: 50,
    };
    const shipment = { shipmentId: "s", routeId: "r", amount: 1, departedAtMs: 0, arrivesAtMs: 100 };

    const start = shipmentPosition(shipment, route, 0);
    const middle = shipmentPosition(shipment, route, 50);

    assert.notDeepEqual(start, middle);
    assert.deepEqual(shipmentPosition(shipment, route, 500), shipmentPosition(shipment, route, 100));
  });

  it("keeps a single hex nearly full size and glows less on small land", () => {
    const outlineOf = (cells: string[]) => {
      const [area = []] = cellsToMultiPolygon(cells, true) as LngLat[][][];
      return { area, ...territoryOutline(area, HOME) };
    };
    const single = outlineOf([HOME]);
    const big = outlineOf(gridDisk(HOME, 6));
    const height = (ring: LngLat[] = []) =>
      Math.max(...ring.map(([, y]) => y)) - Math.min(...ring.map(([, y]) => y));

    assert.ok(height(single.rings[0]) > height(single.area[0]) * 0.8);
    assert.ok(single.glowShare < 0.5);
    assert.equal(big.glowShare, 1);
  });

  it("uses bigger hexes when zoomed out and fits the view around points", () => {
    assert.equal(readableResolution(11, 16, 49, 5), 11);
    assert.ok(readableResolution(11, 9, 49, 5) < 9);
    assert.deepEqual(boundsAround([[1, 5], [3, 2]]), [1, 2, 3, 5]);
    assert.deepEqual(padded([0, 0, 2, 4], 0.5), [-1, -2, 3, 6]);
  });
});
