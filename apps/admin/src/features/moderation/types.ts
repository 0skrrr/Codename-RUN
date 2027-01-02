export const COUNTED = "counted";
export const ENTRIES_PER_PAGE = 30;

export interface Signal {
  code: string;
  points: number;
  value: number;
  otherPlayerId?: string;
  otherRunId?: string;
}

export interface HeldRun {
  playerId: string;
  playerNumber: number;
  playerName: string | null;
  runId: string;
  activity: string;
  kind: string;
  startedAtMs: number;
  finishedAtMs: number;
  uploadedAtMs: number;
  distanceMeters: number;
  suspicionPoints: number;
  signals: readonly Signal[];
}

export interface HeldRunList {
  runs: readonly HeldRun[];
  total: number;
}

export interface ReviewPoint {
  atMs: number;
  latitude: number;
  longitude: number;
  startsSegment: boolean;
  isMock: boolean;
}

export interface HeldRunDetail {
  run: HeldRun;
  points: readonly ReviewPoint[];
}

export interface PlayerOverview {
  playerId: string;
  number: number;
  name: string | null;
  createdAtMs: number;
  suspendedSinceMs: number | null;
  hexes: number;
  countedRuns: number;
  heldRuns: number;
  rejectedRuns: number;
  openReports: number;
}

export interface RunResult {
  status: string;
  reason: string | null;
  distanceMeters: number;
  claimedHexes: number;
}

export interface PlayerRun {
  runId: string;
  startedAtMs: number;
  finishedAtMs: number;
  result: RunResult;
  signals: readonly Signal[];
}

export interface PlayerDetail {
  player: PlayerOverview;
  newestRuns: readonly PlayerRun[];
}

export interface PlayerReport {
  reportId: string;
  playerId: string;
  playerName: string | null;
  reporterId: string;
  reason: string;
  reportedAtMs: number;
}

export interface StrategicPoint {
  id: string;
  name: string;
  latitude: number;
  longitude: number;
  ownerId: string | null;
  strengthPercent: number;
}
