import { call } from "./backend.ts";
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

export const hasPlayer = () => call<boolean>("has_player");
export const playWithoutAccount = () => call<void>("play_without_account");
export const fetchMe = () => call<Fetched<Me>>("me");
export const createAccount = (name: string, password: string) =>
  call<{ readonly recoveryCode: string }>("create_account", { name, password });
export const signIn = (name: string, password: string) => call<void>("sign_in", { name, password });
export const recoverAccount = (name: string, recoveryCode: string, newPassword: string) =>
  call<string>("recover_account", { name, recoveryCode, newPassword });
export const signOut = () => call<void>("sign_out");
export const forgetEndedSession = () => call<void>("forget_ended_session");
export const changeName = (name: string) => call<void>("change_name", { name });
export const changePassword = (currentPassword: string, newPassword: string) =>
  call<void>("change_password", { currentPassword, newPassword });
export const deleteAccount = (password: string | null) =>
  call<void>("delete_account", { password });
export const setPrivateZone = (zone: PrivateZone | null) =>
  call<void>("set_private_zone", { zone });
export const startHoliday = (days: number) => call<void>("start_holiday", { days });
export const endHoliday = () => call<void>("end_holiday");
export const fetchWatches = () => call<WatchList>("watches");
export const linkWatch = (code: string) => call<void>("link_watch", { code });
export const unlinkWatch = (watchId: string) => call<void>("unlink_watch", { watchId });

export const fetchTerritory = ([west, south, east, north]: Bounds, resolution: number) =>
  call<Fetched<Territory>>("territory", { query: { west, south, east, north, resolution } });
export const fetchPlaces = ([west, south, east, north]: Bounds) =>
  call<Fetched<Places>>("places", { west, south, east, north });
export const fetchHex = (hex: string) => call<HexDetail>("hex_detail", { hex });
export const fetchTrade = () => call<Fetched<Trade>>("trade");
export const sendShipment = (routeId: string, amount: number) =>
  call<void>("send_shipment", { routeId, amount });
export const placeBase = (hex: string) => call<void>("place_base", { hex });
export const fetchStandings = () => call<Fetched<Standings>>("standings");
export const reportPlayer = (playerId: string, reason: ReportReason) =>
  call<void>("report_player", { playerId, reason });
export const savedMapArea = () => call<SavedMapArea | null>("map_area");
export const newMapArea = () => call<SavedMapArea | null>("refresh_map_area");

export const fetchServerRuns = (before: string | null) =>
  call<Fetched<RunList>>("server_runs", { before });
export const fetchRunResult = (id: string) => call<RunResult>("run_result", { id });
export const deleteServerRun = (id: string) => call<void>("delete_server_run", { id });
