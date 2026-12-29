import assert from 'node:assert/strict';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { buildExport } from '../src/features/runs/recordingExport.ts';
import { createRecordingStore } from '../src/features/runs/recordingStore.ts';
import { openTestDatabase, point } from './helpers.ts';

const run = { id: 'run-1', activity: 'running', platform: 'android 36', startedAt: 1000 } as const;

test('an unfinished recording and its points survive the app being closed', () => {
  const directory = mkdtempSync(join(tmpdir(), 'gps-recorder-'));
  const path = join(directory, 'recordings.db');
  try {
    const beforeClose = openTestDatabase(path);
    const store = createRecordingStore(beforeClose);
    store.start(run);
    store.addPoints(run.id, [point()]);
    beforeClose.close();

    const afterReopen = openTestDatabase(path);
    const reopened = createRecordingStore(afterReopen);
    assert.equal(reopened.active()?.id, run.id);
    reopened.addPoints(run.id, [point({ recordedAt: 2000 })]);
    assert.deepEqual(reopened.points(run.id).map(({ recordedAt }) => recordedAt), [1000, 2000]);
    afterReopen.close();
  } finally {
    rmSync(directory, { recursive: true });
  }
});

test('a point delivered twice is stored once', () => {
  const store = createRecordingStore(openTestDatabase());
  store.start(run);
  store.addPoints(run.id, [point(), point()]);
  store.addPoints(run.id, [point()]);
  assert.equal(store.points(run.id).length, 1);
});

test('points delivered late come back in the order they were recorded', () => {
  const store = createRecordingStore(openTestDatabase());
  store.start(run);
  store.addPoints(run.id, [point({ recordedAt: 3000 }), point({ recordedAt: 2000 })]);
  assert.deepEqual(store.points(run.id).map(({ recordedAt }) => recordedAt), [2000, 3000]);
});

test('only one recording can be active', () => {
  const store = createRecordingStore(openTestDatabase());
  store.start(run);
  assert.throws(() => store.start({ ...run, id: 'run-2' }));
  store.stop(run.id, 5000);
  store.start({ ...run, id: 'run-2' });
  assert.equal(store.active()?.id, 'run-2');
  assert.deepEqual(store.finished().map(({ id }) => id), ['run-1']);
});

test('stopping twice keeps the first stop time', () => {
  const store = createRecordingStore(openTestDatabase());
  store.start(run);
  store.stop(run.id, 5000);
  store.stop(run.id, 9000);
  assert.equal(store.finished()[0]?.stoppedAt, 5000);
});

test('deleting a recording deletes its location, steps and motion', () => {
  const store = createRecordingStore(openTestDatabase());
  store.start(run);
  store.addPoints(run.id, [point()]);
  store.addSteps(run.id, { measuredAt: 1000, totalSteps: 10 });
  store.addMotion(run.id, { measuredAt: 1000, detected: '{}' });
  store.remove(run.id);
  assert.deepEqual([store.points(run.id), store.steps(run.id), store.motion(run.id)], [[], [], []]);
});

test('the export keeps an unknown mock-location flag apart from a negative one', () => {
  const store = createRecordingStore(openTestDatabase());
  store.start(run);
  store.addPoints(run.id, [
    point({ recordedAt: 1, isMocked: null }),
    point({ recordedAt: 2, isMocked: 0 }),
    point({ recordedAt: 3, isMocked: 1 }),
  ]);
  store.addMotion(run.id, { measuredAt: 1000, detected: '{"running":{"detected":true}}' });
  store.stop(run.id, 5000);
  const [recording] = store.finished();
  assert.ok(recording);
  const exported = JSON.parse(buildExport(store, recording));
  assert.deepEqual(exported.points.map((entry: { isMocked: boolean | null }) => entry.isMocked), [null, false, true]);
  assert.equal(exported.motion[0].detected.running.detected, true);
  assert.equal(exported.recording.activity, 'running');
});
