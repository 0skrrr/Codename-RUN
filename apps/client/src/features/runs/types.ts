export type RunPhase = "unsupported" | "idle" | "recording" | "paused" | "interrupted";

export interface RunStats {
  readonly distanceMeters: number;
  readonly durationMs: number;
  readonly averagePaceSecondsPerKm: number | null;
  readonly currentPaceSecondsPerKm: number | null;
}

export interface RunStatus {
  readonly phase: RunPhase;
  readonly hasPosition: boolean;
  readonly stats: RunStats | null;
}

export interface PastRun {
  readonly id: string;
  readonly startedAtMs: number;
  readonly stats: RunStats;
}

export interface NotificationTexts {
  readonly channelName: string;
  readonly recording: string;
  readonly paused: string;
  readonly pauseAction: string;
  readonly resumeAction: string;
}

export interface UploadSummary {
  readonly waiting: number;
  readonly refused: number;
}
