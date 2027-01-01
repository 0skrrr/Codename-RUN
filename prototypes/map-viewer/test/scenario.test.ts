import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { cumulativeDistances, distanceMeters, pointAlongPath, type LngLat } from "../src/lab/geo.ts";
import { seededRandom } from "../src/lab/random.ts";
import { buildRoadGraph, randomWalk, shortestPath } from "../src/lab/roadGraph.ts";
import { generateScenario, playerColor, usedBandwidth, YOUR_PLAYER_ID } from "../src/lab/scenario.ts";

const CENTER: LngLat = [17.6667, 49.2265];
const STEP = 0.001;

function gridStreets(size: number): LngLat[][] {
  const lines: LngLat[][] = [];
  for (let row = 0; row < size; row++) {
    const horizontal: LngLat[] = [];
    const vertical: LngLat[] = [];
    for (let column = 0; column < size; column++) {
      horizontal.push([CENTER[0] + column * STEP, CENTER[1] + row * STEP]);
      vertical.push([CENTER[0] + row * STEP, CENTER[1] + column * STEP]);
    }
    lines.push(horizontal, vertical);
  }
  return lines;
}

const graph = buildRoadGraph(gridStreets(10), CENTER, 5_000);

describe("geo helpers", () => {
  it("measures about 111 m per 0.001° of latitude", () => {
    assert.ok(Math.abs(distanceMeters([17, 49], [17, 49.001]) - 111.2) < 0.5);
  });

  it("finds the midpoint along a path", () => {
    const path: LngLat[] = [
      [0, 0],
      [0, 1],
    ];
    const [, latitude] = pointAlongPath(path, cumulativeDistances(path), cumulativeDistances(path)[1]! / 2);

    assert.ok(Math.abs(latitude - 0.5) < 1e-9);
  });
});

describe("buildRoadGraph", () => {
  it("joins streets that share a point into one network", () => {
    assert.equal(graph.positions.length, 100);
    assert.equal(Math.max(...graph.neighbors.map((list) => list.length)), 4);
  });

  it("leaves out streets outside the radius", () => {
    assert.equal(buildRoadGraph(gridStreets(10), [0, 0], 1_000).positions.length, 0);
  });
});

describe("randomWalk", () => {
  it("walks at least the requested distance along the streets", () => {
    const path = randomWalk(graph, 0, 2_000, seededRandom(1));
    const walked = cumulativeDistances(path).at(-1) ?? 0;

    assert.ok(walked >= 2_000);
    assert.ok(path.every((point) => graph.positions.includes(point)));
  });
});

describe("shortestPath", () => {
  it("follows the streets the shortest way between two points", () => {
    const from = graph.positions.findIndex(([longitude, latitude]) => longitude === CENTER[0] && latitude === CENTER[1]);
    const to = graph.positions.findIndex(
      ([longitude, latitude]) => longitude === CENTER[0] + 3 * STEP && latitude === CENTER[1] + 2 * STEP,
    );
    const path = shortestPath(graph, from, to) ?? [];

    assert.equal(path.length, 6);
    assert.deepEqual(path[0], graph.positions[from]);
    assert.deepEqual(path.at(-1), graph.positions[to]);
  });
});

describe("generateScenario", () => {
  const options = { seed: 5, players: 3, runsPerPlayer: 2, runLengthMeters: 1_000, tradeRoutes: 2, bandwidthVariation: 1 };

  it("is the same every time for the same seed", () => {
    assert.deepEqual(generateScenario(graph, options), generateScenario(graph, options));
  });

  it("creates the requested players, runs and trade routes", () => {
    const scenario = generateScenario(graph, options);

    assert.equal(scenario.players.length, 3);
    assert.equal(scenario.runs.length, 6);
    assert.equal(scenario.tradeRoutes.length, 2);
    for (const route of scenario.tradeRoutes) {
      assert.ok(route.bandwidth >= 100_000 && route.bandwidth <= 2_000_000);
      assert.ok(route.bandwidthShare >= 0 && route.bandwidthShare <= 1);
    }
  });

  it("sends shipments of tens of thousands that never use more than the route's capacity", () => {
    const scenario = generateScenario(graph, { ...options, tradeRoutes: 12 });

    for (const route of scenario.tradeRoutes) {
      assert.ok(route.shipments.every((shipment) => shipment.amount >= 10_000 && shipment.amount <= 90_000));
      assert.ok(route.shipments.length === 1 || usedBandwidth(route) <= route.bandwidth);
      assert.equal(route.shipments[0]?.ownerId, YOUR_PLAYER_ID);
    }
  });

  it("varies the bandwidth along a route without going below its narrowest part", () => {
    const longGraph = buildRoadGraph(gridStreets(30), CENTER, 5_000);
    const { tradeRoutes } = generateScenario(longGraph, { ...options, tradeRoutes: 12 });

    for (const route of tradeRoutes) {
      const bandwidths = route.segments.map((segment) => segment.bandwidth);
      assert.equal(Math.min(...bandwidths), route.bandwidth);
      assert.ok(Math.max(...bandwidths) <= 2_000_000);
    }
    assert.ok(tradeRoutes.some((route) => new Set(route.segments.map((segment) => segment.bandwidth)).size > 2));
  });

  it("keeps the same bandwidth along the whole route when variation is off", () => {
    const { tradeRoutes } = generateScenario(graph, { ...options, tradeRoutes: 12, bandwidthVariation: 0 });

    for (const route of tradeRoutes) assert.ok(route.segments.every((segment) => segment.bandwidth === route.bandwidth));
  });

  it("splits a route into segments that join up into the whole path", () => {
    for (const route of generateScenario(graph, options).tradeRoutes) {
      const joined = route.segments.flatMap((segment, index) => (index === 0 ? segment.path : segment.path.slice(1)));
      assert.deepEqual(joined, route.path);
    }
  });

  it("makes every trade route start and end at a player's home", () => {
    const scenario = generateScenario(graph, options);
    const homes = new Set(scenario.runs.map((run) => run.path[0]?.join(",")));

    for (const route of scenario.tradeRoutes) {
      assert.ok(homes.has(route.path[0]?.join(",")));
      assert.ok(homes.has(route.path.at(-1)?.join(",")));
    }
  });
});

describe("playerColor", () => {
  it("gives 200 players 200 different colours", () => {
    const colours = Array.from({ length: 200 }, (_, index) => playerColor(index));

    assert.equal(new Set(colours).size, 200);
  });
});
