import { call } from "../../shared/api.ts";
import { button, element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { orNotice, showNotice } from "../../shared/notice.ts";
import { pageTitle, pagedList } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";
import { playerName } from "./format.ts";
import { ENTRIES_PER_PAGE, type PlayerReport } from "./types.ts";

export function reportsPage(): HTMLElement {
  const list = element("div", {});
  show();
  return element("div", {}, pageTitle(t("admin.page.reports"), t("admin.page.reports.about")), list);

  function show(): void {
    const reports = pagedList<PlayerReport>({
      pageSize: ENTRIES_PER_PAGE,
      emptyText: t("admin.reports.empty"),
      load: (_, loaded) => call("GET", `admin/reports?offset=${loaded}`),
      render: (entries) => element("div", { className: "cards" }, ...entries.map(card)),
    });
    list.replaceChildren(reports);
  }

  function card(report: PlayerReport): HTMLElement {
    const close = (): Promise<void> =>
      orNotice(async () => {
        await call("POST", `admin/reports/${report.reportId}/closing`, { note: "" });
        showNotice(t("admin.reports.closed"));
        show();
      });
    return element(
      "section",
      { className: "card" },
      element(
        "header",
        {},
        element("h2", {}, t(`admin.reportReason.${report.reason}`)),
        button(t("admin.reports.close"), close),
      ),
      element("p", {}, element("a", { href: `#players/${report.playerId}` }, playerName(report.playerName))),
      element(
        "p",
        { className: "hint" },
        `${formatTime(report.reportedAtMs)} · `,
        element("a", { href: `#players/${report.reporterId}` }, t("admin.reports.reporter")),
      ),
    );
  }
}
