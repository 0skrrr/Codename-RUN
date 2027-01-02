import { el } from "../../shared/dom.ts";

export function section(title: string, ...content: (HTMLElement | null)[]): HTMLElement {
  const body = el("div", { class: "stack" }, ...content);
  return el("details", { class: "section" }, el("summary", {}, title), body);
}
