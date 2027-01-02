import { button, element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { pageTitle } from "../../shared/page.ts";
import { languageName } from "./controls.ts";
import { textKey } from "./draft.ts";
import { problemText } from "./labels.ts";
import type { Workspace } from "./workspace.ts";

const MAX_TEXT_LENGTH = 400;
const MAX_SHOWN_TEXTS = 60;

export function textsPage(workspace: Workspace): HTMLElement {
  const { draft } = workspace;
  const languages = Object.keys(draft.overview.texts);
  const keys = Object.keys(draft.overview.texts[languages[0] ?? ""] ?? {});
  const search = element("input", { type: "search", placeholder: t("admin.texts.search") });
  search.setAttribute("aria-label", t("admin.texts.search"));
  const onlyChanged = element("input", { type: "checkbox" });
  const list = element("div", { className: "cards" });
  let updates: (() => void)[] = [];
  const draw = (): void => {
    updates = [];
    const found = keys.filter(isWanted);
    list.replaceChildren(...found.slice(0, MAX_SHOWN_TEXTS).map(card));
    if (found.length > MAX_SHOWN_TEXTS) {
      list.append(element("p", { className: "hint" }, t("admin.texts.tooMany", { count: String(found.length) })));
    }
    if (found.length === 0) list.append(element("p", { className: "empty" }, t("admin.texts.noneFound")));
    updates.forEach((update) => update());
  };
  search.addEventListener("input", draw);
  onlyChanged.addEventListener("change", draw);
  const page = element(
    "div",
    {},
    pageTitle(t("admin.page.texts"), t("admin.page.texts.about")),
    element(
      "div",
      { className: "filters" },
      search,
      element("label", {}, onlyChanged, ` ${t("admin.texts.onlyChanged")}`),
    ),
    list,
  );
  const stop = workspace.onUpdate(() => (page.isConnected ? updates.forEach((update) => update()) : stop()));
  draw();
  return page;

  function isWanted(key: string): boolean {
    const ownKeys = languages.map((language) => textKey(language, key));
    if (onlyChanged.checked && ownKeys.every((own) => draft.isDefault(own))) return false;
    const wanted = search.value.trim().toLowerCase();
    return [key, ...ownKeys.map((own) => String(draft.value(own)))].some((text) =>
      text.toLowerCase().includes(wanted),
    );
  }

  function card(key: string): HTMLElement {
    return element(
      "section",
      { className: "card" },
      element("h2", { className: "text-key" }, key),
      ...languages.map((language) => textRow(language, key)),
    );
  }

  function textRow(language: string, key: string): HTMLElement {
    const own = textKey(language, key);
    const input = element("textarea", { value: String(draft.value(own)), rows: 2, lang: language });
    input.maxLength = MAX_TEXT_LENGTH;
    input.setAttribute("aria-label", t("admin.control.inLanguage", { label: key, language: languageName(language) }));
    input.addEventListener("input", () => draft.set(own, input.value.replaceAll("\n", " ")));
    const problem = element("p", { className: "problem", attributes: { role: "alert" } });
    const reset = button(
      t("admin.settings.useDefault"),
      () => {
        draft.reset([own]);
        input.value = String(draft.value(own));
      },
      { className: "quiet" },
    );
    const row = element(
      "div",
      { className: "setting text" },
      element("span", { className: "label" }, languageName(language)),
      element("div", { className: "control" }, input),
      reset,
      problem,
    );
    updates.push(() => {
      reset.hidden = draft.isDefault(own);
      row.classList.toggle("changed", draft.isChanged(own));
      problem.textContent = workspace.problems.filter(({ key }) => key === own).map(problemText).join(" ");
    });
    return row;
  }
}
