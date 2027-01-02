import type { MapArea } from "../types.ts";
import { get, live, query, request } from "./request.ts";

type Values = Record<string, unknown>;
type Command = (values: Values) => Promise<unknown>;

const PLAYER_KEY = "has-player";
const CONFIG_KEY = "app-config";
const NO_RUN = { phase: "unsupported", hasPosition: false, stats: null, plan: null };

const accountCommands: Record<string, Command> = {
  has_player: async () => localStorage.getItem(PLAYER_KEY) !== null,
  play_without_account: () => startSession(request("POST", "players")),
  me: () => live("me"),
  create_account: async (credentials) => {
    if (!localStorage.getItem(PLAYER_KEY)) await startSession(request("POST", "players"));
    return request("POST", "account", credentials);
  },
  sign_in: (credentials) => startSession(request("POST", "sessions", credentials)),
  recover_account: async (values) => {
    const recovered = await startSession(request("POST", "account/recovery", values));
    return (recovered as { recoveryCode: string }).recoveryCode;
  },
  sign_out: () => endSession(request("DELETE", "sessions")),
  forget_ended_session: () => endSession(Promise.resolve(null)),
  change_name: (values) => request("PUT", "account/name", values),
  change_password: (values) => request("PUT", "account/password", values),
  delete_account: (values) => endSession(request("DELETE", "account", values)),
  set_private_zone: ({ zone }) =>
    zone ? request("PUT", "account/private-zone", zone) : request("DELETE", "account/private-zone"),
  start_holiday: (values) => request("POST", "account/holiday", values),
  end_holiday: () => request("DELETE", "account/holiday"),
  watches: () => get("watches"),
  link_watch: (values) => request("POST", "watch-links/confirm", values),
  unlink_watch: ({ watchId }) => request("DELETE", `watches/${segment(watchId)}`),
};

const gameCommands: Record<string, Command> = {
  app_config: readConfig,
  refresh_app_config: readConfig,
  territory: ({ query: box }) => live(`territory${query(box as Values)}`),
  places: (box) => live(`places${query(box)}`),
  hex_detail: ({ hex }) => get(`hexes/${segment(hex)}`),
  trade: () => live("trade"),
  send_shipment: (values) => request("POST", "trade/shipments", values),
  place_base: (values) => request("PUT", "base", values),
  standings: () => live("standings"),
  report_player: (values) => request("POST", "reports", values),
  map_area: async () => null,
  refresh_map_area: readMapArea,
};

const runCommands: Record<string, Command> = {
  run_status: async () => NO_RUN,
  server_runs: ({ before }) => live(`runs${before ? query({ before }) : ""}`),
  run_result: ({ id }) => get(`runs/${segment(id)}/result`),
  delete_server_run: ({ id }) => request("DELETE", `runs/${segment(id)}`),
  run_track: async ({ id }) => trackOf((await get(`runs/${segment(id)}`)) as StoredRun),
};

const commands = { ...accountCommands, ...gameCommands, ...runCommands };

interface StoredRun {
  readonly segments: readonly {
    readonly points: readonly { readonly longitude: number; readonly latitude: number }[];
  }[];
}

export async function callWebsite(name: string, values: Values): Promise<unknown> {
  const command = commands[name];
  if (!command) throw "notSupported";
  return command(values);
}

export function trackOf({ segments }: StoredRun): [number, number][][] {
  return segments
    .map(({ points }) => points.map(({ longitude, latitude }): [number, number] => [longitude, latitude]))
    .filter((points) => points.length > 1);
}

async function readConfig(): Promise<unknown> {
  try {
    const config = await get("app-config");
    localStorage.setItem(CONFIG_KEY, JSON.stringify(config));
    return config;
  } catch (error) {
    const saved = localStorage.getItem(CONFIG_KEY);
    if (saved) return JSON.parse(saved);
    throw error;
  }
}

async function readMapArea(): Promise<unknown> {
  const { areas } = (await get("map/areas")) as { areas: readonly MapArea[] };
  const area = areas[0];
  return area ? { area, packed: await get(`map/areas/${segment(area.id)}`) } : null;
}

async function startSession(answer: Promise<unknown>): Promise<unknown> {
  const value = await answer;
  localStorage.setItem(PLAYER_KEY, "true");
  return value;
}

async function endSession(answer: Promise<unknown>): Promise<void> {
  await answer;
  localStorage.removeItem(PLAYER_KEY);
}

function segment(value: unknown): string {
  return encodeURIComponent(String(value));
}
