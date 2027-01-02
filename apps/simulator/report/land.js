const DEGREE_SCALE = 1e6;
const STREET_SCALE = 1e5;
const VALUES_PER_CHANGE = 3;
const NOBODY = -1;
const METERS_PER_DEGREE = 111195;
const [centerLatitude, centerLongitude] = report.town.center;
const longitudeScale = Math.cos((centerLatitude * Math.PI) / 180);

function toMeters(latitude, longitude) {
  return [
    (longitude - centerLongitude) * longitudeScale * METERS_PER_DEGREE,
    (centerLatitude - latitude) * METERS_PER_DEGREE,
  ];
}

const hexCenters = report.hexes.centers.map(([latitude, longitude]) =>
  toMeters(latitude / DEGREE_SCALE, longitude / DEGREE_SCALE),
);
const hexOutline = report.hexes.outline.map(([latitude, longitude]) => [
  (longitude / DEGREE_SCALE) * longitudeScale * METERS_PER_DEGREE,
  (-latitude / DEGREE_SCALE) * METERS_PER_DEGREE,
]);
const hexRadius = Math.max(0, ...hexOutline.map(([x, y]) => Math.hypot(x, y)));

const streetLines = report.town.streets.map(([kind, steps]) => {
  const at = [0, 0];
  const line = [];
  for (let index = 0; index < steps.length; index += 2) {
    at[0] += steps[index];
    at[1] += steps[index + 1];
    line.push(toMeters(at[1] / STREET_SCALE, at[0] / STREET_SCALE));
  }
  return { kind, line };
});

function landOn(variant, day) {
  const owners = new Int32Array(hexCenters.length).fill(NOBODY);
  const strengths = new Int32Array(hexCenters.length);
  for (const changes of variant.land.slice(0, day)) {
    for (let index = 0; index < changes.length; index += VALUES_PER_CHANGE) {
      owners[changes[index]] = changes[index + 1];
      strengths[changes[index]] = changes[index + 2];
    }
  }
  return { owners, strengths };
}

const cellOf = (x, y) => `${Math.floor(x / (hexRadius * 2))}:${Math.floor(y / (hexRadius * 2))}`;
const hexesByCell = new Map();
hexCenters.forEach(([x, y], index) => {
  const cell = cellOf(x, y);
  hexesByCell.set(cell, [...(hexesByCell.get(cell) ?? []), index]);
});

function hexAt(x, y) {
  let best = { index: null, distance: hexRadius };
  for (const sideways of [-1, 0, 1]) {
    for (const down of [-1, 0, 1]) {
      const cell = cellOf(x + sideways * hexRadius * 2, y + down * hexRadius * 2);
      for (const index of hexesByCell.get(cell) ?? []) {
        const distance = Math.hypot(hexCenters[index][0] - x, hexCenters[index][1] - y);
        if (distance < best.distance) best = { index, distance };
      }
    }
  }
  return best.index;
}
