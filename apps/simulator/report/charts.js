const DAY_VALUES = [
  "ownedHexes",
  "landowners",
  "topPlayerPercent",
  "taken",
  "kilometers",
  "suspectedRuns",
  "hexesOfCheaters",
  "tradeRoutes",
  "deliveredGoods",
];
const VARIANT_COLORS = ["--blue", "--orange", "--aqua", "--yellow"].map((name) => `var(${name})`);
const PLOT = { width: 330, height: 150, left: 46, right: 10, top: 10, bottom: 22 };
const GRID_LINES = 2;
const NICE_STEPS = [1, 2, 2.5, 5, 10];

function dayValue(day, name) {
  return name === "suspectedRuns" ? day.held + day.rejected : day[name];
}

function niceTop(highest) {
  if (highest <= 0) return GRID_LINES;
  const step = highest / GRID_LINES;
  const power = 10 ** Math.floor(Math.log10(step));
  return NICE_STEPS.find((nice) => nice * power >= step) * power * GRID_LINES;
}

function plotScale(top) {
  const days = report.scenario.days;
  const width = PLOT.width - PLOT.left - PLOT.right;
  const height = PLOT.height - PLOT.top - PLOT.bottom;
  return {
    x: (day) => PLOT.left + (days === 1 ? width / 2 : ((day - 1) / (days - 1)) * width),
    y: (value) => PLOT.top + height * (1 - value / top),
    dayAt: (x) => Math.min(days, Math.max(1, Math.round(((x - PLOT.left) / width) * (days - 1)) + 1)),
  };
}

function plotGrid(scale, top) {
  const lines = Array.from({ length: GRID_LINES + 1 }, (_, index) => (top / GRID_LINES) * index);
  const last = report.scenario.days;
  return [
    ...lines.flatMap((value) => [
      draw("line", { x1: PLOT.left, x2: PLOT.width - PLOT.right, y1: scale.y(value), y2: scale.y(value), stroke: "var(--line)" }),
      draw("text", { x: PLOT.left - 6, y: scale.y(value) + 4, "text-anchor": "end" }, compact(value)),
    ]),
    draw("text", { x: scale.x(1), y: PLOT.height - 5, "text-anchor": "middle" }, "1"),
    last > 1 ? draw("text", { x: scale.x(last), y: PLOT.height - 5, "text-anchor": "end" }, String(last)) : null,
  ];
}

function compact(value) {
  return new Intl.NumberFormat(report.language, { notation: "compact", maximumFractionDigits: 1 }).format(value);
}

function plotLine(variant, name, scale, color) {
  const places = variant.days.map((day) => `${scale.x(day.day)},${scale.y(dayValue(day, name))}`);
  return draw("polyline", {
    points: places.join(" "),
    fill: "none",
    stroke: color,
    "stroke-width": 2,
    "stroke-linejoin": "round",
  });
}

function dayMarkers(name, scale) {
  const line = draw("line", { y1: PLOT.top, y2: PLOT.height - PLOT.bottom, stroke: "var(--muted)", "stroke-dasharray": "2 3" });
  const dots = report.variants.map((_, index) =>
    draw("circle", { r: 4, fill: VARIANT_COLORS[index % VARIANT_COLORS.length], stroke: "var(--surface)", "stroke-width": 2 }),
  );
  const show = () => {
    line.setAttribute("x1", scale.x(state.day));
    line.setAttribute("x2", scale.x(state.day));
    dots.forEach((dot, index) => {
      dot.setAttribute("cx", scale.x(state.day));
      dot.setAttribute("cy", scale.y(dayValue(report.variants[index].days[state.day - 1], name)));
    });
  };
  onChange(show);
  show();
  return [line, ...dots];
}

function chart(name) {
  const title = t(`day.${name}`);
  const highest = Math.max(...report.variants.flatMap((variant) => variant.days.map((day) => dayValue(day, name))));
  const top = niceTop(highest);
  const scale = plotScale(top);
  const value = make("div", { class: "chart-value" });
  const showValue = () => {
    const day = current().days[state.day - 1];
    value.textContent = t("day.valueOn", { day: state.day, value: number(dayValue(day, name)) });
  };
  onChange(showValue);
  showValue();
  const svg = draw(
    "svg",
    { viewBox: `0 0 ${PLOT.width} ${PLOT.height}`, role: "img", "aria-label": title },
    ...plotGrid(scale, top),
    ...report.variants.map((variant, index) =>
      plotLine(variant, name, scale, VARIANT_COLORS[index % VARIANT_COLORS.length]),
    ),
    ...dayMarkers(name, scale),
  );
  const dayUnder = (event) => {
    const box = svg.getBoundingClientRect();
    return scale.dayAt(((event.clientX - box.left) / box.width) * PLOT.width);
  };
  svg.addEventListener("click", (event) => change({ day: dayUnder(event) }));
  svg.addEventListener("pointermove", (event) => {
    const day = dayUnder(event);
    const values = report.variants.map((variant) => {
      const shown = number(dayValue(variant.days[day - 1], name));
      return report.variants.length === 1 ? shown : `${variantName(variant)}: ${shown}`;
    });
    showTooltip(event, [t("day.number", { day }), ...values]);
  });
  svg.addEventListener("pointerleave", hideTooltip);
  return make("div", { class: "card chart" }, make("h3", {}, title), value, svg);
}

function chartSection() {
  const hasValues = (name) => report.variants.some((variant) => variant.days.some((day) => dayValue(day, name) > 0));
  const shown = DAY_VALUES.filter(hasValues);
  const legend = report.variants.map((variant, index) =>
    swatch(VARIANT_COLORS[index % VARIANT_COLORS.length], variantName(variant)),
  );
  const columns = [
    { title: t("day.column"), value: (day) => day.day, isNumber: true },
    ...shown.map((name) => ({ title: t(`day.${name}`), value: (day) => dayValue(day, name), isNumber: true })),
  ];
  return make(
    "section",
    {},
    make("h2", {}, t("day.title")),
    make("p", {}, t("day.hint")),
    report.variants.length > 1 ? make("div", { class: "legend" }, ...legend) : null,
    make("div", { class: "charts" }, ...shown.map(chart)),
    make("details", {}, make("summary", {}, t("day.table")), tableOf(columns, () => current().days)),
  );
}
