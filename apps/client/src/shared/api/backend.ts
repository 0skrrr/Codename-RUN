import { invoke, isTauri } from "@tauri-apps/api/core";
import { callWebsite } from "./website/commands.ts";

export const isWebsite = !isTauri();

export function call<Answer>(command: string, values: Record<string, unknown> = {}): Promise<Answer> {
  return isWebsite ? (callWebsite(command, values) as Promise<Answer>) : invoke(command, values);
}
