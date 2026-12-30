import { invoke } from "@tauri-apps/api/core";
import type { AvailableUpdate, Compatibility } from "./statusMessages.ts";

export const appVersion = () => invoke<string>("app_version");
export const checkServer = () => invoke<Compatibility>("check_server");
export const findUpdate = () => invoke<AvailableUpdate | null>("find_update");
export const installUpdate = () => invoke<void>("install_update");
