const SHADES = {
  light: { honest: ["#338ced", "#6aabf1", "#1b64be"], cheater: ["#f47230"], selected: ["#00b894"], street: "#b9b9b4" },
  dark: { honest: ["#338ced", "#1b64be", "#6aabf1"], cheater: ["#e76624"], selected: ["#00a888"], street: "#4a4a4a" },
};
const STREET_WIDTHS = { main: 2, street: 1, path: 0.5 };
const LAND_OPACITY = 0.72;
const ZOOM_STEP = 1.5;
const MAX_ZOOM = 1.5;
const MIN_ZOOM = 0.01;
const PLAY_MS = 450;
const DRAG_PIXELS = 4;
const VIEW_MARGIN = 1.06;
const darkScheme = matchMedia("(prefers-color-scheme: dark)");

const canvas = make("canvas", { role: "img", "aria-label": t("map.description") });
const pen = canvas.getContext("2d");
const view = { x: 0, y: 0, zoom: 0.1 };
let land = landOn(current(), state.day);

function showAllLand() {
  const owned = hexCenters.filter((_, index) => land.owners[index] !== NOBODY);
  const shown = owned.length > 0 ? owned : streetLines.flatMap(({ line }) => line);
  const range = (axis) => {
    const sorted = shown.map((place) => place[axis]).sort((one, other) => one - other);
    return [sorted[Math.floor(sorted.length * 0.01)], sorted[Math.floor(sorted.length * 0.99)]];
  };
  const [[west, east], [north, south]] = [range(0), range(1)];
  view.x = (west + east) / 2;
  view.y = (north + south) / 2;
  const fitting = Math.min(canvas.clientWidth / (east - west), canvas.clientHeight / (south - north)) / VIEW_MARGIN;
  view.zoom = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, fitting));
}

function toScreen([x, y]) {
  return [(x - view.x) * view.zoom + canvas.clientWidth / 2, (y - view.y) * view.zoom + canvas.clientHeight / 2];
}

function groupOf(owner) {
  if (owner === state.player) return "selected";
  return current().players[owner].cheats.length > 0 ? "cheater" : "honest";
}

function drawLand(shades) {
  const paths = new Map();
  const outline = hexOutline.map(([x, y]) => [x * view.zoom, y * view.zoom]);
  const reach = hexRadius * view.zoom;
  land.owners.forEach((owner, index) => {
    if (owner === NOBODY) return;
    const [x, y] = toScreen(hexCenters[index]);
    const isOutside = x < -reach || y < -reach || x > canvas.clientWidth + reach || y > canvas.clientHeight + reach;
    if (isOutside) return;
    const choices = shades[groupOf(owner)];
    const color = choices[owner % choices.length];
    if (!paths.has(color)) paths.set(color, new Path2D());
    const path = paths.get(color);
    outline.forEach(([dx, dy], corner) => path[corner === 0 ? "moveTo" : "lineTo"](x + dx, y + dy));
    path.closePath();
  });
  pen.globalAlpha = LAND_OPACITY;
  for (const [color, path] of paths) {
    pen.fillStyle = color;
    pen.fill(path);
  }
  pen.globalAlpha = 1;
}

function drawStreets(shades) {
  pen.strokeStyle = shades.street;
  for (const [kind, width] of Object.entries(STREET_WIDTHS)) {
    const path = new Path2D();
    for (const street of streetLines.filter((candidate) => candidate.kind === kind)) {
      street.line.forEach((place, index) => path[index === 0 ? "moveTo" : "lineTo"](...toScreen(place)));
    }
    pen.lineWidth = width;
    pen.stroke(path);
  }
}

function drawMap() {
  const shades = darkScheme.matches ? SHADES.dark : SHADES.light;
  canvas.width = canvas.clientWidth * devicePixelRatio;
  canvas.height = canvas.clientHeight * devicePixelRatio;
  pen.setTransform(devicePixelRatio, 0, 0, devicePixelRatio, 0, 0);
  drawStreets(shades);
  drawLand(shades);
}

let isDrawingPlanned = false;

function redrawSoon() {
  if (isDrawingPlanned) return;
  isDrawingPlanned = true;
  requestAnimationFrame(() => {
    isDrawingPlanned = false;
    drawMap();
  });
}

function zoomBy(factor) {
  view.zoom = Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, view.zoom * factor));
  redrawSoon();
}

function hexUnder(event) {
  const box = canvas.getBoundingClientRect();
  const x = (event.clientX - box.left - canvas.clientWidth / 2) / view.zoom + view.x;
  const y = (event.clientY - box.top - canvas.clientHeight / 2) / view.zoom + view.y;
  const hex = hexAt(x, y);
  return hex === null || land.owners[hex] === NOBODY ? null : hex;
}

function describeHex(event) {
  const hex = hexUnder(event);
  if (hex === null) return hideTooltip();
  const player = current().players[land.owners[hex]];
  const cheats = player.cheats.map((cheat) => nameOf("cheat", cheat)).join(", ");
  const lines = [playerName(player), t("map.strength", { value: number(land.strengths[hex]) })];
  showTooltip(event, cheats === "" ? lines : [...lines, t("map.cheats", { cheats })]);
}

function listenToPointer() {
  let drag = null;
  canvas.addEventListener("pointerdown", (event) => {
    drag = { x: event.clientX, y: event.clientY, moved: 0 };
    canvas.setPointerCapture(event.pointerId);
  });
  canvas.addEventListener("pointermove", (event) => {
    if (drag === null) return describeHex(event);
    const [dx, dy] = [event.clientX - drag.x, event.clientY - drag.y];
    drag = { x: event.clientX, y: event.clientY, moved: drag.moved + Math.hypot(dx, dy) };
    view.x -= dx / view.zoom;
    view.y -= dy / view.zoom;
    redrawSoon();
  });
  canvas.addEventListener("pointerup", (event) => {
    const isClick = drag !== null && drag.moved < DRAG_PIXELS;
    drag = null;
    if (!isClick) return;
    const hex = hexUnder(event);
    const owner = hex === null ? null : land.owners[hex];
    change({ player: owner === state.player ? null : owner });
  });
  canvas.addEventListener("pointercancel", () => (drag = null));
  canvas.addEventListener("pointerleave", hideTooltip);
}

function dayControls() {
  const { days } = report.scenario;
  const label = make("output", { class: "day-label" });
  const slider = make("input", {
    class: "day-slider",
    type: "range",
    min: 1,
    max: days,
    "aria-label": t("map.day"),
    oninput: () => change({ day: Number(slider.value) }),
  });
  let timer = null;
  const button = make("button", { type: "button", onclick: () => (timer === null ? play() : stop()) });
  const stop = () => {
    clearInterval(timer);
    timer = null;
    button.textContent = t("map.play");
  };
  const play = () => {
    button.textContent = t("map.stop");
    if (state.day === days) change({ day: 1 });
    timer = setInterval(() => (state.day < days ? change({ day: state.day + 1 }) : stop()), PLAY_MS);
  };
  const show = () => {
    slider.value = state.day;
    label.textContent = t("map.dayOf", { day: state.day, days });
  };
  onChange(show);
  show();
  stop();
  return make("div", { class: "row" }, button, slider, label);
}

function mapLegend() {
  return make(
    "div",
    { class: "legend" },
    swatch("var(--blue)", t("map.honest")),
    swatch("var(--orange)", t("map.cheater")),
    swatch("var(--aqua)", t("map.selected")),
  );
}

function mapSection() {
  const button = (label, sign, onclick) => make("button", { type: "button", "aria-label": label, title: label, onclick }, sign);
  const buttons = make(
    "div",
    { class: "map-buttons" },
    button(t("map.zoomIn"), "+", () => zoomBy(ZOOM_STEP)),
    button(t("map.zoomOut"), "−", () => zoomBy(1 / ZOOM_STEP)),
    button(t("map.showAll"), "⤢", () => {
      showAllLand();
      redrawSoon();
    }),
  );
  listenToPointer();
  onChange((changes) => {
    if (changes.day !== undefined || changes.variant !== undefined) land = landOn(current(), state.day);
    redrawSoon();
  });
  darkScheme.addEventListener("change", redrawSoon);
  return make(
    "section",
    {},
    make("h2", {}, t("map.title")),
    make("p", {}, t("map.hint")),
    mapLegend(),
    make("div", { class: "map-frame" }, canvas, buttons, make("span", { class: "map-credit" }, report.town.attribution)),
    dayControls(),
  );
}

function startMap() {
  showAllLand();
  drawMap();
  new ResizeObserver(redrawSoon).observe(canvas);
}
