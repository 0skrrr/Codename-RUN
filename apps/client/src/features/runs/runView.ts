import type { RunPhase, RunStatus } from "./types.ts";

export interface RunView {
  readonly phaseKey: string;
  readonly recordKey: string;
  readonly canRecord: boolean;
  readonly canPause: boolean;
  readonly canFinish: boolean;
  readonly showsBatteryHelp: boolean;
}

const KNOWN_ERRORS: readonly unknown[] = [
  "notSupported",
  "locationDenied",
  "locationOff",
  "recorderFailed",
  "storageFailed",
];
const FALLBACK_ERROR = "recorderFailed";

export function runView({ phase, hasPosition }: Omit<RunStatus, "stats">): RunView {
  const isRecording = phase === "recording";
  const isHalted = phase === "paused" || phase === "interrupted";
  return {
    phaseKey: isRecording && !hasPosition ? "runs.phase.waitingForGps" : phaseKey(phase),
    recordKey: isHalted ? "runs.action.resume" : "runs.action.start",
    canRecord: !isRecording,
    canPause: isRecording,
    canFinish: isHalted,
    showsBatteryHelp: phase === "idle" || phase === "interrupted",
  };
}

export function runErrorKey(error: unknown): string {
  return `runs.error.${KNOWN_ERRORS.includes(error) ? String(error) : FALLBACK_ERROR}`;
}

function phaseKey(phase: RunPhase): string {
  return `runs.phase.${phase}`;
}
