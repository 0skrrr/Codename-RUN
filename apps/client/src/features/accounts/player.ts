import { fetchMe, forgetEndedSession, hasPlayer } from "../../shared/api/commands.ts";
import type { Me } from "../../shared/api/types.ts";
import { isPlaying, isSessionEnded, load } from "../../shared/connection.ts";
import { Signal } from "../../shared/signal.ts";

const REFRESH_INTERVAL_MS = 60_000;

export const player = new Signal<Me | null>(null);

export async function refreshPlayer(): Promise<void> {
  isPlaying.set(await hasPlayer().catch(() => true));
  if (!isPlaying.value) player.set(null);
  const me = await load(fetchMe);
  if (me) player.set(me);
}

export function keepPlayerFresh(): void {
  setInterval(() => {
    if (!document.hidden && !isSessionEnded.value) void refreshPlayer();
  }, REFRESH_INTERVAL_MS);
}

export async function leaveEndedSession(): Promise<void> {
  await forgetEndedSession();
  isPlaying.set(false);
  isSessionEnded.set(false);
  player.set(null);
}
