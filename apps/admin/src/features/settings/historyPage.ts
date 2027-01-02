import { call } from "../../shared/api.ts";
import { openDialog } from "../../shared/dialog.ts";
import { button, element } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { showNotice } from "../../shared/notice.ts";
import { pagedList, pageTitle } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";
import { changeList } from "./changeList.ts";
import type { Revision, SettingsDocument } from "./types.ts";
import type { Workspace } from "./workspace.ts";

const REVISIONS_PER_PAGE = 30;
const FIRST_REVISION = 1;
const BUILT_IN = { revision: 0, document: { settings: {}, texts: {} } };

export function historyPage(workspace: Workspace, redraw: () => void): HTMLElement {
  return element(
    "div",
    {},
    pageTitle(
      t("admin.page.history"),
      t("admin.page.history.about"),
      button(t("admin.history.builtIn"), () => confirmRestore(BUILT_IN)),
    ),
    pagedList<Revision>({
      pageSize: REVISIONS_PER_PAGE,
      emptyText: t("admin.history.empty"),
      load: (last) => call("GET", `admin/settings/revisions${last ? `?before=${last.revision}` : ""}`),
      render: (revisions) =>
        element("div", { className: "cards" }, ...revisions.map((revision, index) => card(revision, revisions[index + 1]))),
    }),
  );

  function card(revision: Revision, previous: Revision | undefined): HTMLElement {
    const isLive = revision.revision === workspace.draft.overview.revision;
    const title = t("admin.history.revision", { revision: String(revision.revision) });
    const { restoredRevision } = revision;
    return element(
      "section",
      { className: "card" },
      element(
        "header",
        {},
        element("h2", {}, title, isLive && element("span", { className: "badge" }, t("admin.history.live"))),
        !isLive && button(t("admin.history.restore"), () => confirmRestore(revision)),
      ),
      element("p", { className: "hint" }, `${formatTime(revision.publishedAtMs)} · ${revision.adminName}`),
      restoredRevision !== null &&
        element("p", {}, restoredText(restoredRevision)),
      revision.note !== "" && element("p", {}, revision.note),
      changesSince(revision, previous?.document),
    );
  }

  function restoredText(restored: number): string {
    if (restored === BUILT_IN.revision) return t("admin.history.restoredBuiltIn");
    return t("admin.history.restored", { revision: String(restored) });
  }

  function changesSince(revision: Revision, previous?: SettingsDocument): HTMLElement | null {
    const older = revision.revision === FIRST_REVISION ? BUILT_IN.document : previous;
    return older ? changeList(workspace.draft.changesBetween(older, revision.document)) : null;
  }

  function confirmRestore(target: Pick<Revision, "revision" | "document">): void {
    const { draft } = workspace;
    openDialog({
      title: t("admin.history.restoreTitle"),
      content: [
        element("p", {}, t("admin.publish.explanation")),
        changeList(draft.changesBetween(draft.overview.document, target.document)),
      ],
      confirmLabel: t("admin.history.restoreConfirm"),
      onConfirm: async () => {
        await workspace.restore(target.revision);
        redraw();
        showNotice(t("admin.history.restoreDone"));
      },
    });
  }
}
