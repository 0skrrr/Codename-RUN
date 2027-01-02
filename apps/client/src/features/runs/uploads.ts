import { Signal } from "../../shared/signal.ts";
import { uploadRuns } from "./commands.ts";
import type { UploadSummary } from "./types.ts";

const RETRY_INTERVAL_MS = 5 * 60 * 1000;

export const uploadSummary = new Signal<UploadSummary>({ waiting: 0, refused: 0 });
let isUploading = false;
let isRequestedAgain = false;

export function keepUploading(): void {
  setInterval(() => void uploadWaitingRuns(), RETRY_INTERVAL_MS);
  addEventListener("online", () => void uploadWaitingRuns());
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
      uploadSummary.set((await uploadRuns()) ?? { waiting: 0, refused: 0 });
    } while (isRequestedAgain);
  } catch (error) {
    console.warn("Runs could not be uploaded", error);
  } finally {
    isUploading = false;
  }
}
