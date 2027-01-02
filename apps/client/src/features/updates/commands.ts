import { Channel, invoke } from "@tauri-apps/api/core";
import type { AvailableUpdate, Compatibility } from "./statusMessages.ts";

interface DownloadProgress {
  readonly percent: number;
}

export const appVersion = () => invoke<string>("app_version");
export const checkServer = () => invoke<Compatibility>("check_server");
export const findUpdate = () => invoke<AvailableUpdate | null>("find_update");

export function installUpdate(showPercent: (percent: number) => void): Promise<void> {
  const onProgress = new Channel<DownloadProgress>(({ percent }) => showPercent(percent));
  return invoke("install_update", { onProgress });
}
