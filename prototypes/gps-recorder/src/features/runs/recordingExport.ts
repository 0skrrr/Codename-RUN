import type { Recording, RecordingStore } from './recordingStore.ts';

const EXPORT_FORMAT_VERSION = 1;

export function buildExport(store: RecordingStore, recording: Recording): string {
  return JSON.stringify({
    formatVersion: EXPORT_FORMAT_VERSION,
    recording,
    points: store.points(recording.id).map((point) => ({
      ...point,
      isMocked: point.isMocked === null ? null : point.isMocked === 1,
    })),
    steps: store.steps(recording.id),
    motion: store.motion(recording.id).map(({ measuredAt, detected }) => ({
      measuredAt,
      detected: JSON.parse(detected) as unknown,
    })),
  });
}
