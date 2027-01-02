import { invoke } from "@tauri-apps/api/core";
import type { Bounds, PackedArea } from "../../features/map/types.ts";
import type {
  HexDetail,
  MapArea,
  Me,
  Places,
  PrivateZone,
  RunList,
  RunResult,
  Standings,
  Territory,
  Trade,
  WatchList,
} from "./types.ts";

export interface Fetched<Value> {
  readonly value: Value;
  readonly isLive: boolean;
}

export interface SavedMapArea {
  readonly area: MapArea;
  readonly packed: PackedArea;
}

export type ReportReason = "cheating" | "offensiveName";

export const hasPlayer = () => invoke<boolean>("has_player");
export const playWithoutAccount = () => invoke<void>("play_without_account");
export const fetchMe = () => invoke<Fetched<Me>>("me");
export const createAccount = (name: string, password: string) =>
  invoke<{ readonly recoveryCode: string }>("create_account", { name, password });
export const signIn = (name: string, password: string) => invoke<void>("sign_in", { name, password });
export const recoverAccount = (name: string, recoveryCode: string, newPassword: string) =>
  invoke<string>("recover_account", { name, recoveryCode, newPassword });
export const signOut = () => invoke<void>("sign_out");
export const forgetEndedSession = () => invoke<void>("forget_ended_session");
export const changeName = (name: string) => invoke<void>("change_name", { name });
export const changePassword = (currentPassword: string, newPassword: string) =>
  invoke<void>("change_password", { currentPassword, newPassword });
export const deleteAccount = (password: string | null) =>
  invoke<void>("delete_account", { password });
export const setPrivateZone = (zone: PrivateZone | null) =>
  invoke<void>("set_private_zone", { zone });
export const startHoliday = (days: number) => invoke<void>("start_holiday", { days });
export const endHoliday = () => invoke<void>("end_holiday");
export const fetchWatches = () => invoke<WatchList>("watches");
export const linkWatch = (code: string) => invoke<void>("link_watch", { code });
export const unlinkWatch = (watchId: string) => invoke<void>("unlink_watch", { watchId });

export const fetchTerritory = ([west, south, east, north]: Bounds, resolution: number) =>
  invoke<Fetched<Territory>>("territory", { query: { west, south, east, north, resolution } });
export const fetchPlaces = ([west, south, east, north]: Bounds) =>
  invoke<Fetched<Places>>("places", { west, south, east, north });
export const fetchHex = (hex: string) => invoke<HexDetail>("hex_detail", { hex });
export const fetchTrade = () => invoke<Fetched<Trade>>("trade");
export const sendShipment = (routeId: string, amount: number) =>
  invoke<void>("send_shipment", { routeId, amount });
export const placeBase = (hex: string) => invoke<void>("place_base", { hex });
export const fetchStandings = () => invoke<Fetched<Standings>>("standings");
export const reportPlayer = (playerId: string, reason: ReportReason) =>
  invoke<void>("report_player", { playerId, reason });
export const savedMapArea = () => invoke<SavedMapArea | null>("map_area");
export const newMapArea = () => invoke<SavedMapArea | null>("refresh_map_area");

export const fetchServerRuns = (before: string | null) =>
  invoke<Fetched<RunList>>("server_runs", { before });
export const fetchRunResult = (id: string) => invoke<RunResult>("run_result", { id });
export const deleteServerRun = (id: string) => invoke<void>("delete_server_run", { id });
