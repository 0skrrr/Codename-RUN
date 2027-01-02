function cell(column, row) {
  const value = column.show ? column.show(row) : column.value(row);
  const content = typeof value === "number" ? number(value) : value;
  return make("td", { class: column.isNumber ? "number" : null }, content);
}

function tableOf(columns, rows, { isSelected = () => false, onSelect = null, sortedBy = null } = {}) {
  let order = { column: sortedBy, isDescending: true };
  const head = make("tr");
  const body = make("tbody");
  const compare = (one, other) => {
    const [first, second] = [order.column.value(one), order.column.value(other)];
    const ascending = typeof first === "number" ? first - second : String(first).localeCompare(String(second), report.language);
    return order.isDescending ? -ascending : ascending;
  };
  const sortBy = (column) => {
    order = { column, isDescending: order.column === column ? !order.isDescending : Boolean(column.isNumber) };
    show();
  };
  const show = () => {
    const sorted = order.column === null ? rows() : [...rows()].sort(compare);
    head.replaceChildren(
      ...columns.map((column) => {
        const isSorted = order.column === column;
        const direction = order.isDescending ? "descending" : "ascending";
        const button = make("button", { type: "button", onclick: () => sortBy(column) }, column.title);
        return make("th", { class: column.isNumber ? "number" : null, "aria-sort": isSorted ? direction : null }, button);
      }),
    );
    body.replaceChildren(
      ...sorted.map((row) => {
        const attributes = { class: isSelected(row) ? "is-selected" : null };
        if (onSelect !== null) Object.assign(attributes, { onclick: () => onSelect(row), style: "cursor: pointer" });
        return make("tr", attributes, ...columns.map((column) => cell(column, row)));
      }),
    );
  };
  onChange(({ variant, player }) => (variant !== undefined || (player !== undefined && onSelect !== null)) && show());
  show();
  return make("div", { class: "table-frame", tabindex: "0" }, make("table", {}, make("thead", {}, head), body));
}

function verdicts(parts) {
  const shown = parts.filter(({ runs }) => runs > 0);
  const label = shown.map(({ name, runs }) => `${name}: ${runs}`).join(", ");
  const segments = shown.map(({ runs, color }) => make("span", { style: `flex: ${runs}; background: ${color}` }));
  return make(
    "div",
    { class: "verdicts", role: "img", "aria-label": label, onpointermove: (event) => showTooltip(event, label.split(", ")), onpointerleave: hideTooltip },
    ...segments,
  );
}

function signalList(row) {
  const signals = row.signals.map(({ signal, runs }) => `${nameOf("signal", signal)} ${runs}×`);
  const reasons = Object.entries(row.reasons)
    .filter(([reason]) => reason !== "underReview")
    .map(([reason, runs]) => `${nameOf("reason", reason)} ${runs}×`);
  return [...reasons, ...signals].join(", ") || "–";
}

function tableSection(id, isShown, ...content) {
  return isShown ? make("section", {}, make("h2", {}, t(`${id}.title`)), make("p", {}, t(`${id}.hint`)), ...content) : null;
}

function cheatSection() {
  const caught = (row) => percent(row.rejected + row.held + row.countedAsRide, row.runs);
  const parts = (row) => [
    { name: t("verdict.rejected"), runs: row.rejected, color: "var(--blue)" },
    { name: t("verdict.held"), runs: row.held, color: "var(--blue-soft)" },
    { name: t("verdict.asRide"), runs: row.countedAsRide, color: "var(--muted)" },
    { name: t("verdict.gotThrough"), runs: row.counted - row.countedAsRide, color: "var(--orange)" },
  ];
  const caughtColumn = {
    title: t("cheats.caught"),
    value: caught,
    show: (row) => t("unit.percent", { value: number(caught(row)) }),
    isNumber: true,
  };
  const columns = [
    { title: t("cheats.cheat"), value: (row) => nameOf("cheat", row.cheat) },
    { title: t("table.runs"), value: (row) => row.runs, isNumber: true },
    caughtColumn,
    { title: t("table.verdicts"), value: (row) => row.counted, show: (row) => verdicts(parts(row)) },
    { title: t("cheats.claimed"), value: (row) => row.claimedHexes, isNumber: true },
    { title: t("table.signals"), value: signalList },
  ];
  const legend = make(
    "div",
    { class: "legend" },
    swatch("var(--blue)", t("verdict.rejected")),
    swatch("var(--blue-soft)", t("verdict.held")),
    swatch("var(--muted)", t("verdict.asRide")),
    swatch("var(--orange)", t("verdict.gotThrough")),
  );
  return tableSection("cheats", current().cheats.length > 0, legend, tableOf(columns, () => current().cheats, { sortedBy: caughtColumn }));
}

function honestSection() {
  const wrong = (row) => row.held + row.wronglyRejected;
  const parts = (row) => [
    { name: t("verdict.counted"), runs: row.counted, color: "var(--blue)" },
    { name: t("verdict.ordinary"), runs: row.ordinaryRejections, color: "var(--muted)" },
    { name: t("verdict.suspected"), runs: wrong(row), color: "var(--orange)" },
  ];
  const wrongColumn = { title: t("verdict.suspected"), value: wrong, isNumber: true };
  const columns = [
    { title: t("table.persona"), value: (row) => nameOf("persona", row.persona) },
    { title: t("table.runs"), value: (row) => row.runs, isNumber: true },
    wrongColumn,
    { title: t("verdict.asRide"), value: (row) => row.countedAsRide, isNumber: true },
    { title: t("table.verdicts"), value: (row) => row.counted, show: (row) => verdicts(parts(row)) },
    { title: t("honest.suspicion"), value: (row) => row.highestSuspicion, isNumber: true },
    { title: t("table.signals"), value: signalList },
  ];
  const legend = make(
    "div",
    { class: "legend" },
    swatch("var(--blue)", t("verdict.counted")),
    swatch("var(--muted)", t("verdict.ordinary")),
    swatch("var(--orange)", t("verdict.suspected")),
  );
  return tableSection("honest", current().honest.length > 0, legend, tableOf(columns, () => current().honest, { sortedBy: wrongColumn }));
}

function playerSection() {
  const hexes = { title: t("players.hexes"), value: (row) => row.hexes, isNumber: true };
  const columns = [
    { title: t("players.player"), value: playerName, show: selectButton },
    { title: t("players.activity"), value: (row) => nameOf("activity", row.activity) },
    { title: t("table.runs"), value: (row) => row.runs, isNumber: true },
    { title: t("players.kilometers"), value: (row) => row.kilometers, isNumber: true },
    { title: t("players.gained"), value: (row) => row.gainedHexes, isNumber: true },
    hexes,
    { title: t("players.cheats"), value: (row) => row.cheats.map((cheat) => nameOf("cheat", cheat)).join(", ") || "–" },
  ];
  const indexOf = (row) => row.number - 1;
  const select = (row) => change({ player: state.player === indexOf(row) ? null : indexOf(row) });
  const options = { isSelected: (row) => state.player === indexOf(row), onSelect: select, sortedBy: hexes };
  return tableSection("players", true, tableOf(columns, () => current().players, options));
}

function selectButton(player) {
  const isSelected = String(state.player === player.number - 1);
  return make("button", { type: "button", "aria-pressed": isSelected }, playerName(player));
}

function speedSection() {
  const slowest = { title: t("speeds.slowestPart"), value: (row) => row.slowestFivePercentMs, isNumber: true };
  const columns = [
    { title: t("speeds.request"), value: (row) => row.request },
    { title: t("speeds.count"), value: (row) => row.count, isNumber: true },
    { title: t("speeds.refused"), value: (row) => row.refused, isNumber: true },
    { title: t("speeds.failed"), value: (row) => row.failed, isNumber: true },
    { title: t("speeds.middle"), value: (row) => row.middleMs, isNumber: true },
    slowest,
    { title: t("speeds.slowest"), value: (row) => row.slowestMs, isNumber: true },
  ];
  return tableSection("speeds", true, tableOf(columns, () => current().speeds, { sortedBy: slowest }));
}

function problemSection() {
  const columns = [
    { title: t("day.column"), value: (row) => row.day, isNumber: true },
    { title: t("problems.kind"), value: (row) => nameOf("problem", row.kind) },
    { title: t("problems.detail"), value: (row) => row.detail },
  ];
  const isShown = report.variants.some((variant) => variant.problems.length > 0);
  return tableSection("problems", isShown, tableOf(columns, () => current().problems));
}
