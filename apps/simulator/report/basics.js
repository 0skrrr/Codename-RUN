const report = JSON.parse(document.getElementById("report-data").textContent);
const oneDecimal = new Intl.NumberFormat(report.language, { maximumFractionDigits: 1 });
const state = { variant: 0, day: report.scenario.days, player: null };
const listeners = [];

function t(key, values = {}) {
  const text = report.texts[`simulator.${key}`] ?? key;
  return text.replace(/\{(\w+)\}/g, (_, name) => values[name] ?? "");
}

function nameOf(group, id) {
  return report.texts[`simulator.${group}.${id}`] ?? id;
}

function number(value) {
  return oneDecimal.format(Math.round(value * 10) / 10 + 0);
}

function percent(part, whole) {
  return whole === 0 ? 0 : (part / whole) * 100;
}

function fill(element, attributes, children) {
  for (const [name, value] of Object.entries(attributes)) {
    if (name.startsWith("on")) {
      element.addEventListener(name.slice(2), value);
    } else if (value !== null && value !== false) {
      element.setAttribute(name, value);
    }
  }
  element.append(...children.filter((child) => child !== null));
  return element;
}

function make(tag, attributes = {}, ...children) {
  return fill(document.createElement(tag), attributes, children);
}

function draw(tag, attributes = {}, ...children) {
  return fill(document.createElementNS("http://www.w3.org/2000/svg", tag), attributes, children);
}

function current() {
  return report.variants[state.variant];
}

function variantName(variant) {
  return variant.name;
}

function playerName(player) {
  return t("report.playerName", { persona: nameOf("persona", player.persona), number: player.number });
}

function change(changes) {
  Object.assign(state, changes);
  listeners.forEach((listener) => listener(changes));
}

function onChange(listener) {
  listeners.push(listener);
}

function swatch(color, label) {
  return make("span", {}, make("span", { class: "swatch", style: `background: ${color}` }), label);
}

const tooltip = make("div", { class: "tooltip", hidden: "" });

function showTooltip(event, lines) {
  tooltip.replaceChildren(...lines.map((line) => make("div", {}, line)));
  tooltip.hidden = false;
  const { width, height } = tooltip.getBoundingClientRect();
  const isNearRight = event.clientX + width + 24 > innerWidth;
  tooltip.style.left = `${isNearRight ? event.clientX - width - 12 : event.clientX + 14}px`;
  tooltip.style.top = `${Math.min(event.clientY + 14, innerHeight - height - 8)}px`;
}

function hideTooltip() {
  tooltip.hidden = true;
}
