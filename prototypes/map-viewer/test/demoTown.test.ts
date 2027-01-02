import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { buildDemoTown } from "../src/app/demoTown.ts";
import type { LngLat } from "../src/lab/geo.ts";
import { buildRoadGraph } from "../src/lab/roadGraph.ts";

const STREETS = 30;
const STREET_GAP = 0.001;
const ORIGIN: LngLat = [17.66, 49.22];
const at = (column: number, row: number): LngLat => [ORIGIN[0] + column * STREET_GAP, ORIGIN[1] + row * STREET_GAP];
const range = Array.from({ length: STREETS }, (_, index) => index);
const streets = range.flatMap((line) => [range.map((step) => at(line, step)), range.map((step) => at(step, line))]);
const graph = buildRoadGraph(streets, at(STREETS / 2, STREETS / 2), 10_000);
const options = {
  seed: 3,
  players: 4,
  runsPerPlayer: 4,
  loopRadiusMeters: 350,
  tradeRoutes: 2,
  nowMs: 1_000_000_000,
  rules: {
    maxStrength: 3,
    maxLoopHexes: 1_000,
    resolution: 11,
    capacityPerRun: 200,
    maxCapacity: 1_000,
    goodsPerHexPerDay: 1,
    storageLimit: 5_000,
    speedKmh: 1,
  },
};
const town = buildDemoTown(graph, options);

describe("buildDemoTown", () => {
  it("is the same for the same seed", () => {
    assert.deepEqual(buildDemoTown(graph, options), town);
  });

  it("gives every hex one owner and a strength within the rules", () => {
    const hexes = town.territory.owners.flatMap((owner) => owner.hexes);

    assert.equal(new Set(hexes.map(([hex]) => hex)).size, hexes.length);
    assert.ok(hexes.every(([, strength]) => strength >= 100 && strength <= 300));
    assert.equal(town.territory.owners.filter(({ owner }) => owner.isMe).length, 1);
  });

  it("limits each trade route to its narrowest hex and starts it at my base", () => {
    assert.equal(town.trade.routes.length, 2);
    for (const route of town.trade.routes) {
      assert.equal(route.hexes[0]?.[0], town.trade.baseHex);
      assert.equal(route.capacityPerDay, Math.min(...route.hexes.map(([, capacity]) => capacity)));
      assert.ok(route.hexes.every(([, capacity]) => capacity <= options.rules.maxCapacity));
    }
  });

  it("keeps shipments on the way at the given moment", () => {
    for (const shipment of town.trade.shipments) {
      assert.ok(shipment.departedAtMs < options.nowMs && shipment.arrivesAtMs > options.nowMs);
    }
  });

  it("gives a strategic point to whoever holds its hex", () => {
    const owners = new Set(town.territory.owners.map(({ owner }) => owner.playerId));

    assert.ok(town.places.strategicPoints.length > 0);
    for (const { owner } of town.places.strategicPoints) assert.ok(owner === null || owners.has(owner.playerId));
  });
});
