import { requiredElement } from "../../shared/elements.ts";
import { language, t } from "../../shared/i18n.ts";
import { deleteRun, pastRuns } from "./commands.ts";
import { formatDistance, formatDuration, formatPace, formatStart } from "./format.ts";
import type { PastRun } from "./types.ts";
import { uploadWaitingRuns } from "./uploads.ts";

const list = requiredElement("past-runs-list");
const emptyMessage = requiredElement("past-runs-empty");

export async function showPastRuns(onError: (error: unknown) => void): Promise<void> {
  requiredElement("past-runs").hidden = false;
  requiredElement("past-runs-title").textContent = t("runs.past.title");
  try {
    const runs = await pastRuns();
    emptyMessage.textContent = runs.length === 0 ? t("runs.past.empty") : "";
    list.replaceChildren(...runs.map((run) => pastRunItem(run, onError)));
  } catch (error) {
    onError(error);
  }
}

function pastRunItem(run: PastRun, onError: (error: unknown) => void): HTMLLIElement {
  const start = formatStart(run.startedAtMs, language);
  const title = document.createElement("strong");
  title.textContent = start;
  const summary = document.createElement("span");
  summary.textContent = t("runs.past.summary", {
    distance: formatDistance(run.stats.distanceMeters, language),
    duration: formatDuration(run.stats.durationMs),
    pace: formatPace(run.stats.averagePaceSecondsPerKm),
  });
  const description = document.createElement("div");
  description.append(title, summary);

  const item = document.createElement("li");
  item.append(description, deleteButton(run.id, start, onError));
  return item;
}

function deleteButton(
  id: string,
  start: string,
  onError: (error: unknown) => void,
): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.textContent = t("runs.past.delete");
  button.setAttribute("aria-label", t("runs.past.deleteLabel", { start }));
  button.addEventListener(
    "click",
    () => {
      button.textContent = t("runs.past.confirmDelete");
      button.setAttribute("aria-label", t("runs.past.confirmDeleteLabel", { start }));
      button.addEventListener("click", () => void removeRun(id, onError), { once: true });
    },
    { once: true },
  );
  return button;
}

async function removeRun(id: string, onError: (error: unknown) => void): Promise<void> {
  try {
    await deleteRun(id);
  } catch (error) {
    onError(error);
  }
  await showPastRuns(onError);
  void uploadWaitingRuns();
}
