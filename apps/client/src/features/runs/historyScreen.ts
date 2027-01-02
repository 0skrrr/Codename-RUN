import { isWebsite } from "../../shared/api/backend.ts";
import { deleteServerRun, fetchServerRuns } from "../../shared/api/commands.ts";
import type { RunSummary } from "../../shared/api/types.ts";
import { attempt, load } from "../../shared/connection.ts";
import { actionButton, confirmButton, el } from "../../shared/dom.ts";
import { type Fact, factList } from "../../shared/facts.ts";
import { formatDateTime, language, t } from "../../shared/i18n.ts";
import { deleteRun, pastRuns } from "./commands.ts";
import { formatDistance, formatDuration, formatPace } from "./format.ts";
import { type HistoryRun, mergeRuns } from "./history.ts";
import { reasonText, resultFacts } from "./resultView.ts";
import type { PastRun, UploadSummary } from "./types.ts";
import { uploadSummary, uploadWaitingRuns } from "./uploads.ts";

export interface HistoryOptions {
  readonly canRecord: boolean;
  readonly onOpen: (run: HistoryRun) => void;
}

export const RUN_LIST_ID = "past-runs-list";
const APP_DOWNLOADS = "https://github.com/0skrrr/Codename-RUN/releases/latest";
const MILLISECONDS_PER_SECOND = 1000;
const METERS_PER_KILOMETER = 1000;

export async function historyScreen(options: HistoryOptions): Promise<HTMLElement> {
  const phoneRuns = options.canRecord ? await pastRuns().catch((): PastRun[] => []) : [];
  const firstPage = await load(() => fetchServerRuns(null));
  let serverRuns: readonly RunSummary[] = firstPage?.runs ?? [];
  let next = firstPage?.next ?? null;
  const list = el("ul", { class: "list", id: RUN_LIST_ID });
  const empty = el("p", { class: "empty" });
  const message = el("p", { class: "problem", role: "alert" });
  const more = actionButton(t("runs.past.more"), () => void attempt(more, message, showMore));
  const show = () => {
    const runs = mergeRuns(phoneRuns, serverRuns);
    list.replaceChildren(...runs.map((run) => historyItem(run, options.onOpen)));
    empty.textContent = runs.length > 0 ? "" : emptyText(options.canRecord);
    more.hidden = next === null;
  };

  async function showMore(): Promise<void> {
    const { value } = await fetchServerRuns(next);
    serverRuns = [...serverRuns, ...value.runs];
    next = value.next;
    show();
  }

  show();
  const title = el("h1", {}, t("navigation.runs"));
  return el("div", { class: "page" }, title, uploadLines(), list, empty, appLink(), more, message);
}

export function runDetail(
  run: HistoryRun,
  onShowOnMap: () => void,
  onBack: () => void,
): HTMLElement {
  const message = el("p", { class: "problem", role: "alert" });
  const remove = confirmButton(
    t("runs.past.delete"),
    t("runs.past.confirmDelete"),
    () => void attempt(remove, message, () => removeRun(run)).then((isDone) => isDone && onBack()),
    { class: "danger" },
  );
  const reason = run.state === "counted" ? "" : reasonText(run.result?.reason ?? null);
  return el(
    "div",
    { class: "page" },
    actionButton(t("runs.past.back"), onBack, { class: "quiet back" }),
    el("h1", {}, formatDateTime(run.startedAtMs)),
    factList(runFacts(run), "numbers"),
    el("div", { class: `verdict ${run.state}` }, stateTag(run), el("p", {}, explanation(run, reason))),
    run.result ? factList(resultFacts(run.result), "facts") : null,
    actionButton(t("runs.past.showOnMap"), onShowOnMap, { class: "phone-only" }),
    remove,
    message,
  );
}

function historyItem(run: HistoryRun, onOpen: (run: HistoryRun) => void): HTMLElement {
  const button = actionButton("", () => onOpen(run), { class: "list-button" });
  const [first, second, pace] = runFacts(run).map(([, value]) => value);
  const summary = [first, second, ...(pace ? [t("runs.pacePerKm", { pace })] : [])];
  button.append(
    el("strong", {}, formatDateTime(run.startedAtMs)),
    el("span", {}, summary.join(" · ")),
    stateTag(run),
  );
  return el("li", {}, button);
}

function stateTag({ state }: HistoryRun): HTMLElement {
  return el("span", { class: `tag ${state}` }, t(`runs.state.${state}`));
}

function explanation({ state }: HistoryRun, reason: string): string {
  const text = t(`runs.stateText.${state}`);
  return reason ? `${text} ${reason}` : text;
}

function runFacts({ distanceMeters, durationMs }: HistoryRun): Fact[] {
  const time: Fact = [t("runs.stat.time"), formatDuration(durationMs)];
  if (!distanceMeters) return [time];
  const pace = durationMs / MILLISECONDS_PER_SECOND / (distanceMeters / METERS_PER_KILOMETER);
  return [
    [t("runs.stat.distance"), formatDistance(distanceMeters, language)],
    time,
    [t("runs.stat.averagePace"), formatPace(pace)],
  ];
}

async function removeRun(run: HistoryRun): Promise<void> {
  if (run.isOnPhone) await deleteRun(run.id);
  else await deleteServerRun(run.id);
  void uploadWaitingRuns();
}

function uploadLines(): HTMLElement {
  const waiting = el("p", { id: "uploads-waiting", role: "status" });
  const refused = el("p", { id: "uploads-refused", role: "status" });
  const lines = el("div", { class: "upload-lines" }, waiting, refused);
  const stop = uploadSummary.subscribe((summary) => {
    waiting.textContent = countText("runs.upload.waiting", summary, "waiting");
    refused.textContent = countText("runs.upload.refused", summary, "refused");
    if (!lines.isConnected && lines.dataset.shown) stop();
    lines.dataset.shown = "true";
  });
  return lines;
}

function countText(key: string, summary: UploadSummary, name: keyof UploadSummary): string {
  return summary[name] > 0 ? t(key, { count: String(summary[name]) }) : "";
}

function appLink(): HTMLElement | null {
  if (!isWebsite) return null;
  const attributes = { class: "button", href: APP_DOWNLOADS, target: "_blank", rel: "noreferrer" };
  return el("a", attributes, t("runs.getApp"));
}

function emptyText(canRecord: boolean): string {
  return t(canRecord ? "runs.past.empty" : "runs.past.emptyComputer");
}
