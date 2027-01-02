import type { Value } from "./types.ts";

const SVG = "http://www.w3.org/2000/svg";
const COLUMNS = 11;
const ROWS = 9;
const HEX_RADIUS = 17;
const WIDTH = 290;
const HEIGHT = 224;
const ROAD_WIDTH = 2.5;
const PATH_WIDTH = 1.2;

const TERRAIN = [
  "ffggbbbgfff",
  "fggbbbbbgff",
  "gbbbbbbbbgf",
  "bbbbbbbbbbg",
  "wwwbbbbbwww",
  "bbwwwwwwwbb",
  "gbbbbbbbbbg",
  "fgobbbbbogf",
  "ffoogbbgoff",
];
const GROUND_NAMES: Readonly<Record<string, string>> = {
  f: "forest",
  g: "green",
  b: "built",
  w: "water",
  o: "open",
};
const YOURS = new Set(["3,1", "4,1", "3,2", "4,2", "5,2", "4,3", "5,3", "3,3"]);
const RIVALS: readonly ReadonlySet<string>[] = [
  new Set(["7,1", "8,1", "7,2", "8,2", "8,3"]),
  new Set(["1,6", "2,6", "3,6", "2,7"]),
  new Set(["7,6", "8,6", "8,7", "7,7"]),
];
const TRADE_ROUTE = ["4,3", "5,4", "5,5", "5,6", "5,7"];
const ROADS = ["M-5 78L120 92 190 84 300 104", "M132 -5L150 92 158 230"];
const PATHS = ["M-5 190Q90 120 150 150T300 170"];

type Read = (name: string) => Value;

export function previewMap(read: Read): SVGElement {
  const map = shape("svg", { viewBox: `0 0 ${WIDTH} ${HEIGHT}`, class: "app-map", "aria-hidden": "true" });
  map.append(shape("rect", { width: WIDTH, height: HEIGHT, fill: read("ground.background") }));
  const tileScale = Number(read("ground.tileScale"));
  TERRAIN.slice(0, ROWS).forEach((row, y) => {
    [...row].slice(0, COLUMNS).forEach((code, x) => {
      const fill = read(`ground.${GROUND_NAMES[code] ?? "open"}`);
      map.append(hex(`${x},${y}`, tileScale, { fill }));
    });
  });
  const line = { fill: "none", "stroke-linecap": "round" };
  const pathStyle = { ...line, stroke: read("ground.pathColor"), "stroke-width": PATH_WIDTH };
  const roadWidth = ROAD_WIDTH * Number(read("ground.roadWidth"));
  const roadStyle = { ...line, stroke: read("ground.roadColor"), "stroke-width": roadWidth };
  map.append(...PATHS.map((d) => shape("path", { d, ...pathStyle })));
  map.append(...ROADS.map((d) => shape("path", { d, ...roadStyle })));
  const colors = read("rivals.colors") as readonly string[];
  RIVALS.forEach((hexes, index) => {
    map.append(territory(hexes, colors[index % colors.length] ?? "", "rivals", read));
  });
  map.append(territory(YOURS, String(read("you.color")), "you", read));
  map.append(...tradeRoute(read));
  return map;
}

function territory(hexes: ReadonlySet<string>, color: string, owner: string, read: Read): SVGElement {
  const group = shape("g", { fill: color, stroke: color });
  for (const place of hexes) {
    group.append(hex(place, 1, { "fill-opacity": read(`${owner}.fillOpacity`), stroke: "none" }));
  }
  const border = { fill: "none", "stroke-linecap": "round", d: outline(hexes) };
  const width = Number(read(`${owner}.borderWidth`));
  const glowWidth = width + Number(read("territory.glowWidth"));
  group.append(shape("path", { ...border, "stroke-width": glowWidth, "stroke-opacity": 0.18 }));
  group.append(shape("path", { ...border, "stroke-width": width }));
  return group;
}

function tradeRoute(read: Read): SVGElement[] {
  const smallest = Number(read("trade.minSize"));
  const largest = Number(read("trade.maxSize"));
  return TRADE_ROUTE.map((place, index) => {
    const size = smallest + ((largest - smallest) * index) / (TRADE_ROUTE.length - 1);
    return hex(place, size, {
      fill: read("trade.color"),
      stroke: read("trade.outline"),
      "stroke-width": 1.5,
    });
  });
}

function hex(place: string, scale: number, attributes: Attributes): SVGElement {
  return shape("polygon", { points: corners(place, scale).join(" "), ...attributes });
}

function outline(hexes: ReadonlySet<string>): string {
  const sides = new Map<string, string>();
  for (const place of hexes) {
    const points = corners(place, 1);
    points.forEach((from, index) => {
      const to = points[(index + 1) % points.length] ?? from;
      if (!sides.delete(`${to} ${from}`)) sides.set(`${from} ${to}`, `M${from}L${to}`);
    });
  }
  return [...sides.values()].join("");
}

function corners(place: string, scale: number): string[] {
  const [column = 0, row = 0] = place.split(",").map(Number);
  const width = Math.sqrt(3) * HEX_RADIUS;
  const centerX = width * (column + (row % 2) / 2);
  const centerY = HEX_RADIUS * 1.5 * row + HEX_RADIUS / 2;
  return Array.from({ length: 6 }, (_, corner) => {
    const angle = (Math.PI / 3) * corner + Math.PI / 6;
    const x = centerX + HEX_RADIUS * scale * Math.cos(angle);
    const y = centerY + HEX_RADIUS * scale * Math.sin(angle);
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  });
}

type Attributes = Readonly<Record<string, Value>>;

function shape(tag: string, attributes: Attributes): SVGElement {
  const created = document.createElementNS(SVG, tag);
  for (const [name, value] of Object.entries(attributes)) created.setAttribute(name, String(value));
  return created;
}
