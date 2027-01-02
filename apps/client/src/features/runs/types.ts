export type RunPhase = "unsupported" | "idle" | "recording" | "paused" | "interrupted";

export interface RunStats {
  readonly distanceMeters: number;
  readonly durationMs: number;
  readonly averagePaceSecondsPerKm: number | null;
  readonly currentPaceSecondsPerKm: number | null;
}

export type Activity = "run" | "ride";
export type RunKind = "territory" | "tradeRoute";

export interface RunPlan {
  readonly activity: Activity;
  readonly kind: RunKind;
}

export type Track = [longitude: number, latitude: number][][];
export type UploadState = "waiting" | "uploaded" | "refused";

export interface RunStatus {
  readonly phase: RunPhase;
  readonly hasPosition: boolean;
  readonly stats: RunStats | null;
  readonly plan: RunPlan | null;
}

export interface PastRun {
  readonly id: string;
  readonly startedAtMs: number;
  readonly stats: RunStats;
  readonly plan: RunPlan;
  readonly upload: UploadState;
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
