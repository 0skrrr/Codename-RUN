import type { Activity } from './activities.ts';

type SqlValue = string | number | null;

export interface RecordingDatabase {
  execSync(source: string): void;
  runSync(source: string, params: SqlValue[]): unknown;
  getFirstSync<Row>(source: string, params: SqlValue[]): Row | null;
  getAllSync<Row>(source: string, params: SqlValue[]): Row[];
  withTransactionSync(task: () => void): void;
}

export interface Recording {
  id: string;
  activity: Activity;
  platform: string;
  startedAt: number;
  stoppedAt: number | null;
}

export interface TrackPoint {
  recordedAt: number;
  receivedAt: number;
  latitude: number;
  longitude: number;
  accuracy: number | null;
  altitude: number | null;
  altitudeAccuracy: number | null;
  speed: number | null;
  heading: number | null;
  isMocked: number | null;
}

export interface StepSample {
  measuredAt: number;
  totalSteps: number;
}

export interface MotionSample {
  measuredAt: number;
  detected: string;
}

const SCHEMA = `
  PRAGMA journal_mode = WAL;
  PRAGMA foreign_keys = ON;
  CREATE TABLE IF NOT EXISTS recordings (
    id TEXT PRIMARY KEY,
    activity TEXT NOT NULL,
    platform TEXT NOT NULL,
    startedAt INTEGER NOT NULL,
    stoppedAt INTEGER
  );
  CREATE UNIQUE INDEX IF NOT EXISTS oneActiveRecording
    ON recordings ((stoppedAt IS NULL)) WHERE stoppedAt IS NULL;
  CREATE TABLE IF NOT EXISTS points (
    recordingId TEXT NOT NULL REFERENCES recordings (id) ON DELETE CASCADE,
    recordedAt REAL NOT NULL,
    receivedAt REAL NOT NULL,
    latitude REAL NOT NULL,
    longitude REAL NOT NULL,
    accuracy REAL,
    altitude REAL,
    altitudeAccuracy REAL,
    speed REAL,
    heading REAL,
    isMocked INTEGER,
    PRIMARY KEY (recordingId, recordedAt)
  );
  CREATE TABLE IF NOT EXISTS steps (
    recordingId TEXT NOT NULL REFERENCES recordings (id) ON DELETE CASCADE,
    measuredAt REAL NOT NULL,
    totalSteps INTEGER NOT NULL,
    PRIMARY KEY (recordingId, measuredAt)
  );
  CREATE TABLE IF NOT EXISTS motion (
    recordingId TEXT NOT NULL REFERENCES recordings (id) ON DELETE CASCADE,
    measuredAt REAL NOT NULL,
    detected TEXT NOT NULL,
    PRIMARY KEY (recordingId, measuredAt)
  );
`;

const INSERT_POINT = `
  INSERT OR IGNORE INTO points (
    recordingId, recordedAt, receivedAt, latitude, longitude,
    accuracy, altitude, altitudeAccuracy, speed, heading, isMocked
  ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
`;

const SELECT_POINTS = `
  SELECT recordedAt, receivedAt, latitude, longitude, accuracy,
    altitude, altitudeAccuracy, speed, heading, isMocked
  FROM points WHERE recordingId = ? ORDER BY recordedAt
`;

export function createRecordingStore(database: RecordingDatabase) {
  database.execSync(SCHEMA);

  return {
    start(recording: Omit<Recording, 'stoppedAt'>): void {
      database.runSync('INSERT INTO recordings (id, activity, platform, startedAt) VALUES (?, ?, ?, ?)', [
        recording.id,
        recording.activity,
        recording.platform,
        recording.startedAt,
      ]);
    },

    stop(recordingId: string, stoppedAt: number): void {
      database.runSync('UPDATE recordings SET stoppedAt = ? WHERE id = ? AND stoppedAt IS NULL', [
        stoppedAt,
        recordingId,
      ]);
    },

    remove(recordingId: string): void {
      database.runSync('DELETE FROM recordings WHERE id = ?', [recordingId]);
    },

    active(): Recording | null {
      return database.getFirstSync<Recording>('SELECT * FROM recordings WHERE stoppedAt IS NULL', []);
    },

    finished(): Recording[] {
      return database.getAllSync<Recording>(
        'SELECT * FROM recordings WHERE stoppedAt IS NOT NULL ORDER BY startedAt DESC',
        [],
      );
    },

    addPoints(recordingId: string, points: TrackPoint[]): void {
      database.withTransactionSync(() => {
        for (const point of points) {
          database.runSync(INSERT_POINT, [
            recordingId,
            point.recordedAt,
            point.receivedAt,
            point.latitude,
            point.longitude,
            point.accuracy,
            point.altitude,
            point.altitudeAccuracy,
            point.speed,
            point.heading,
            point.isMocked,
          ]);
        }
      });
    },

    points(recordingId: string): TrackPoint[] {
      return database.getAllSync<TrackPoint>(SELECT_POINTS, [recordingId]);
    },

    addSteps(recordingId: string, sample: StepSample): void {
      database.runSync('INSERT OR REPLACE INTO steps (recordingId, measuredAt, totalSteps) VALUES (?, ?, ?)', [
        recordingId,
        sample.measuredAt,
        sample.totalSteps,
      ]);
    },

    steps(recordingId: string): StepSample[] {
      return database.getAllSync<StepSample>(
        'SELECT measuredAt, totalSteps FROM steps WHERE recordingId = ? ORDER BY measuredAt',
        [recordingId],
      );
    },

    addMotion(recordingId: string, sample: MotionSample): void {
      database.runSync('INSERT OR REPLACE INTO motion (recordingId, measuredAt, detected) VALUES (?, ?, ?)', [
        recordingId,
        sample.measuredAt,
        sample.detected,
      ]);
    },

    motion(recordingId: string): MotionSample[] {
      return database.getAllSync<MotionSample>(
        'SELECT measuredAt, detected FROM motion WHERE recordingId = ? ORDER BY measuredAt',
        [recordingId],
      );
    },
  };
}

export type RecordingStore = ReturnType<typeof createRecordingStore>;
