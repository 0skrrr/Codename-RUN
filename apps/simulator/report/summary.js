const PERCENT_GOALS = ["honestSuspected", "cheatsCaught", "cheatCaught", "playersWithLand", "landOfTopPlayer"];

function goalUnit(goal) {
  if (PERCENT_GOALS.includes(goal.goal)) return "percent";
  return goal.goal === "slowestAnswers" ? "milliseconds" : "plain";
}

function goalCard(goal) {
  const unit = goalUnit(goal);
  const value = (amount) => t(`unit.${unit}`, { value: number(amount) });
  const cheat = goal.cheat === null ? "" : nameOf("cheat", goal.cheat);
  const wanted = t(goal.isLimit ? "goal.atMost" : "goal.atLeast", { value: value(goal.wanted) });
  return make(
    "div",
    { class: "card" },
    make("h3", {}, t(`goal.${goal.goal}`, { cheat })),
    make("div", { class: "goal-value" }, value(goal.reached)),
    make(
      "div",
      { class: "goal-state" },
      make("span", { class: `mark ${goal.isMet ? "met" : "missed"}`, "aria-hidden": "true" }, goal.isMet ? "✓" : "!"),
      make("b", {}, t(goal.isMet ? "goal.met" : "goal.missed")),
      ` ${wanted}`,
    ),
  );
}

function goalSection() {
  const cards = make("div", { class: "goals" });
  const show = () => cards.replaceChildren(...current().goals.map(goalCard));
  onChange(({ variant }) => variant !== undefined && show());
  show();
  return cards;
}

function variantSwitch() {
  if (report.variants.length < 2) return null;
  const buttons = report.variants.map((variant, index) =>
    make("button", { type: "button", onclick: () => change({ variant: index }) }, variantName(variant)),
  );
  const show = () =>
    buttons.forEach((button, index) => button.setAttribute("aria-pressed", String(index === state.variant)));
  onChange(show);
  show();
  return make("div", { class: "row variants", role: "group", "aria-label": t("report.variants") }, ...buttons);
}

function heading() {
  const { scenario, town } = report;
  const facts = t("report.facts", {
    players: number(current().players.length),
    days: number(scenario.days),
    town: town.name,
    seed: scenario.seed,
  });
  return make("header", {}, make("h1", {}, scenario.name), make("p", {}, scenario.description), make("p", {}, facts));
}
