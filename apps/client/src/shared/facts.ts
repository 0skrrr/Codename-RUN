import { el } from "./dom.ts";

export type Fact = readonly [label: string, value: string];

export function factList(facts: readonly Fact[], className: string): HTMLDListElement {
  return el(
    "dl",
    { class: className },
    ...facts.map(([label, value]) => el("div", {}, el("dt", {}, label), el("dd", {}, value))),
  );
}
