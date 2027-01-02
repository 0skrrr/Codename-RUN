import { call } from "../../shared/api.ts";
import { element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { pagedList, pageTitle } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";

const ENTRIES_PER_PAGE = 50;
const COLUMNS = ["time", "admin", "action", "note"] as const;

interface LogEntry {
  id: number;
  happenedAtMs: number;
  adminName: string;
  action: string;
  target: string;
  note: string;
}

export function logPage(): HTMLElement {
  return element(
    "div",
    {},
    pageTitle(t("admin.page.log"), t("admin.page.log.about")),
    pagedList<LogEntry>({
      pageSize: ENTRIES_PER_PAGE,
      emptyText: t("admin.log.empty"),
      load: (last) => call("GET", `admin/log${last ? `?before=${last.id}` : ""}`),
      render: table,
    }),
  );
}

function table(entries: readonly LogEntry[]): HTMLElement {
  const head = COLUMNS.map((column) => element("th", { scope: "col" }, t(`admin.log.${column}`)));
  const rows = entries.map((entry) =>
    element(
      "tr",
      {},
      element("td", {}, formatTime(entry.happenedAtMs)),
      element("td", {}, entry.adminName),
      element("td", {}, t(`admin.log.action.${entry.action}`, { target: entry.target })),
      element("td", {}, entry.note),
    ),
  );
  return element(
    "div",
    { className: "table-scroll" },
    element(
      "table",
      {},
      element("thead", {}, element("tr", {}, ...head)),
      element("tbody", {}, ...rows),
    ),
  );
}
