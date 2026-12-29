import assert from 'node:assert/strict';
import { test } from 'node:test';
import { distanceBetween, summarizeTrack } from '../src/features/runs/trackSummary.ts';
import { point } from './helpers.ts';

test('a thousandth of a degree north is about 111 metres', () => {
  const distance = distanceBetween({ latitude: 49.226, longitude: 17.667 }, { latitude: 49.227, longitude: 17.667 });
  assert.ok(Math.abs(distance - 111.2) < 0.5);
});

test('an empty track has an empty summary', () => {
  assert.deepEqual(summarizeTrack([], []), {
    pointCount: 0,
    distanceMeters: 0,
    longestGapMs: 0,
    mockedPointCount: 0,
    totalSteps: 0,
  });
});

test('inaccurate points add no distance but still count as signal', () => {
  const summary = summarizeTrack(
    [
      point({ recordedAt: 0 }),
      point({ recordedAt: 1000, latitude: 50, accuracy: 900 }),
      point({ recordedAt: 2000, latitude: 51, accuracy: null }),
      point({ recordedAt: 3000 }),
    ],
    [],
  );
  assert.equal(summary.distanceMeters, 0);
  assert.equal(summary.pointCount, 4);
  assert.equal(summary.longestGapMs, 1000);
});

test('the summary reports the longest gap, mocked points and latest step total', () => {
  const summary = summarizeTrack(
    [point({ recordedAt: 0 }), point({ recordedAt: 1000, isMocked: 1 }), point({ recordedAt: 61_000, isMocked: null })],
    [
      { measuredAt: 0, totalSteps: 3 },
      { measuredAt: 1000, totalSteps: 120 },
    ],
  );
  assert.equal(summary.longestGapMs, 60_000);
  assert.equal(summary.mockedPointCount, 1);
  assert.equal(summary.totalSteps, 120);
});
