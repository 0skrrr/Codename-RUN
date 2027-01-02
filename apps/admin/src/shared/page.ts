import { failureText } from "./api.ts";
import { button, element, replaceChildren } from "./dom.ts";
import { t } from "./i18n.ts";

export function pageTitle(title: string, explanation: string, ...actions: HTMLElement[]): HTMLElement {
  return element(
    "header",
    { className: "page-title" },
    element("div", {}, element("h1", {}, title), element("p", {}, explanation)),
    actions.length > 0 && element("div", { className: "actions" }, ...actions),
  );
}

export function loadInto(
  parent: HTMLElement,
  load: () => Promise<readonly (Node | string)[]>,
): Promise<void> {
  parent.setAttribute("aria-busy", "true");
  return load()
    .then((children) => replaceChildren(parent, ...children))
    .catch((error: unknown) => {
      const retry = button(t("admin.page.retry"), () => loadInto(parent, load));
      replaceChildren(parent, element("p", { className: "problem" }, failureText(error)), retry);
    })
    .finally(() => parent.removeAttribute("aria-busy"));
}

export interface PagedListOptions<Entry> {
  load: (after: Entry | undefined, loaded: number) => Promise<readonly Entry[]>;
  pageSize: number;
  emptyText: string;
  render: (entries: readonly Entry[]) => Node;
}

export function pagedList<Entry>(options: PagedListOptions<Entry>): HTMLElement {
  const content = element("div", { className: "list" });
  const entries: Entry[] = [];
  let hasMore = true;
  const showMore = (): Promise<void> =>
    loadInto(content, async () => {
      const page = await options.load(entries.at(-1), entries.length);
      entries.push(...page);
      hasMore = page.length === options.pageSize;
      if (entries.length === 0) return [element("p", { className: "empty" }, options.emptyText)];
      const more = button(t("admin.page.more"), showMore);
      return hasMore ? [options.render(entries), more] : [options.render(entries)];
    });
  void showMore();
  return content;
}
