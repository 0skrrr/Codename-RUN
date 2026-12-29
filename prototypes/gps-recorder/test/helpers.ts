import { DatabaseSync } from 'node:sqlite';
import type { RecordingDatabase, TrackPoint } from '../src/features/runs/recordingStore.ts';

export function openTestDatabase(path = ':memory:'): RecordingDatabase & { close: () => void } {
  const database = new DatabaseSync(path);
  return {
    execSync: (source) => database.exec(source),
    runSync: (source, params) => database.prepare(source).run(...params),
    getFirstSync: <Row>(source: string, params: (string | number | null)[]) =>
      (database.prepare(source).get(...params) as Row | undefined) ?? null,
    getAllSync: <Row>(source: string, params: (string | number | null)[]) =>
      database.prepare(source).all(...params) as Row[],
    withTransactionSync: (task) => {
      database.exec('BEGIN');
      try {
        task();
        database.exec('COMMIT');
      } catch (error) {
        database.exec('ROLLBACK');
        throw error;
      }
    },
    close: () => database.close(),
  };
}

export function point(overrides: Partial<TrackPoint> = {}): TrackPoint {
  return {
    recordedAt: 1000,
    receivedAt: 1500,
    latitude: 49.2265,
    longitude: 17.667,
    accuracy: 5,
    altitude: 230,
    altitudeAccuracy: 3,
    speed: 3,
    heading: 90,
    isMocked: 0,
    ...overrides,
  };
}
