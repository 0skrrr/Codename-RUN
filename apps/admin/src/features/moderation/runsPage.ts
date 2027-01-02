import { call } from "../../shared/api.ts";
import { openDialog } from "../../shared/dialog.ts";
import { button, element, field } from "../../shared/dom.ts";
import { t } from "../../shared/i18n.ts";
import { showNotice } from "../../shared/notice.ts";
import { loadInto, pageTitle, pagedList } from "../../shared/page.ts";
import { formatTime } from "../../shared/time.ts";
import { duration, kilometers, playerName, signalList, speed, topSpeed } from "./format.ts";
import { trackMap } from "./trackMap.ts";
import { COUNTED, ENTRIES_PER_PAGE, type HeldRun, type HeldRunDetail, type HeldRunList, type RunResult } from "./types.ts";

export const MAX_NOTE_LENGTH = 200;

export function runsPage(): HTMLElement {
  const content = element("div", { className: "list" });
  showList();
  return element("div", {}, pageTitle(t("admin.page.runs"), t("admin.page.runs.about")), content);

  function showList(): void {
    const waiting = element("p", { className: "hint" });
    const runs = pagedList<HeldRun>({
      pageSize: ENTRIES_PER_PAGE,
      emptyText: t("admin.runs.empty"),
      load: async (_, loaded) => {
        const page = await call<HeldRunList>("GET", `admin/held-runs?offset=${loaded}`);
        waiting.textContent = page.total > 0 ? t("admin.runs.waiting", { count: String(page.total) }) : "";
        return page.runs;
      },
      render: (entries) => element("div", { className: "cards" }, ...entries.map(card)),
    });
    content.replaceChildren(waiting, runs);
  }

  function card(run: HeldRun): HTMLElement {
    return element(
      "section",
      { className: "card" },
      element(
        "header",
        {},
        element("h2", {}, playerName(run.playerName, run.playerNumber)),
        button(t("admin.runs.open"), () => showRun(run), { className: "primary" }),
      ),
      element("p", { className: "hint" }, summary(run)),
      signalList(run.signals),
    );
  }

  function showRun({ playerId, runId }: HeldRun): Promise<void> {
    return loadInto(content, async () => {
      const path = `admin/held-runs/${playerId}/${runId}`;
      const { run, points } = await call<HeldRunDetail>("GET", path);
      const durationMs = run.finishedAtMs - run.startedAtMs;
      return [
        element("p", {}, button(t("admin.runs.back"), showList)),
        element(
          "section",
          { className: "card run-review" },
          trackMap(points),
          element(
            "div",
            {},
            element(
              "h2",
              {},
              element("a", { href: `#players/${playerId}` }, playerName(run.playerName, run.playerNumber)),
            ),
            element("p", { className: "hint" }, summary(run)),
            facts([
              ["duration", duration(durationMs)],
              ["averageSpeed", speed(run.distanceMeters, durationMs)],
              ["topSpeed", topSpeed(points)],
              ["uploaded", formatTime(run.uploadedAtMs)],
              ["suspicion", String(run.suspicionPoints)],
            ]),
            signalList(run.signals),
            element("p", { className: "hint" }, t("admin.runs.fairness")),
            element(
              "div",
              { className: "actions" },
              button(t("admin.runs.approve"), () => confirmDecision(path, "approve"), { className: "primary" }),
              button(t("admin.runs.reject"), () => confirmDecision(path, "reject")),
            ),
          ),
        ),
      ];
    });
  }

  function confirmDecision(path: string, decision: "approve" | "reject"): void {
    const note = element("input", { type: "text", maxLength: MAX_NOTE_LENGTH });
    openDialog({
      title: t(`admin.runs.${decision}Title`),
      content: [
        element("p", {}, t(`admin.runs.${decision}Text`)),
        field(t("admin.publish.note"), note),
      ],
      confirmLabel: t(`admin.runs.${decision}`),
      isDangerous: decision === "reject",
      onConfirm: async () => {
        const input = { decision, note: note.value };
        const result = await call<RunResult>("POST", `${path}/decision`, input);
        showNotice(outcome(decision, result));
        showList();
      },
    });
  }
}

function outcome(decision: "approve" | "reject", { status, reason }: RunResult): string {
  if (decision === "reject" || status === COUNTED) return t(`admin.runs.${decision}Done`);
  return t("admin.runs.approveRefused", { reason: t(`admin.runReason.${reason ?? "unknown"}`) });
}

function summary(run: HeldRun): string {
  return [
    t(`admin.activity.${run.activity}`),
    t(`admin.runKind.${run.kind}`),
    kilometers(run.distanceMeters),
    formatTime(run.startedAtMs),
  ].join(" · ");
}

export function facts(entries: readonly (readonly [string, string])[]): HTMLElement {
  return element(
    "dl",
    {},
    ...entries.map(([name, value]) =>
      element("div", {}, element("dt", {}, t(`admin.fact.${name}`)), element("dd", {}, value)),
    ),
  );
}
