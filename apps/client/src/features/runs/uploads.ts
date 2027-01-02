import { requiredElement } from "../../shared/elements.ts";
import { t } from "../../shared/i18n.ts";
import { uploadRuns } from "./commands.ts";

const RETRY_INTERVAL_MS = 5 * 60 * 1000;

let isUploading = false;
let isRequestedAgain = false;

export function keepUploading(): void {
  setInterval(() => void uploadWaitingRuns(), RETRY_INTERVAL_MS);
  void uploadWaitingRuns();
}

export async function uploadWaitingRuns(): Promise<void> {
  if (isUploading) {
    isRequestedAgain = true;
    return;
  }
  isUploading = true;
  try {
    do {
      isRequestedAgain = false;
      const summary = await uploadRuns();
      showCount("uploads-waiting", "runs.upload.waiting", summary?.waiting ?? 0);
      showCount("uploads-refused", "runs.upload.refused", summary?.refused ?? 0);
    } while (isRequestedAgain);
  } catch (error) {
    console.warn("Runs could not be uploaded", error);
  } finally {
    isUploading = false;
  }
}

function showCount(elementId: string, key: string, count: number): void {
  requiredElement(elementId).textContent = count > 0 ? t(key, { count: String(count) }) : "";
}
