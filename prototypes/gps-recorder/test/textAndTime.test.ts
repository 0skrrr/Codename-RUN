import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { ACTIVITIES } from '../src/features/runs/activities.ts';
import { formatDistance, formatDuration } from '../src/features/runs/format.ts';
import { toTrackPoint } from '../src/features/runs/locationPoint.ts';
import { stepWindowEnds } from '../src/features/runs/stepWindows.ts';
import { pickLanguage, translate } from '../src/shared/translate.ts';

function readLocale(language: string): Record<string, string> {
  return JSON.parse(readFileSync(new URL(`../../../locales/${language}.json`, import.meta.url), 'utf8'));
}

test('Czech and English have the same keys and a name for every activity', () => {
  const english = readLocale('en');
  assert.deepEqual(Object.keys(readLocale('cs')).sort(), Object.keys(english).sort());
  for (const activity of ACTIVITIES) assert.ok(english[`gpsRecorder.activity.${activity}`]);
});

test('values are filled into texts and other locales fall back to English', () => {
  assert.equal(translate({ greeting: 'Recording: {activity}' }, 'greeting', { activity: 'Run' }), 'Recording: Run');
  assert.equal(pickLanguage('cs-CZ'), 'cs');
  assert.equal(pickLanguage('de-DE'), 'en');
});

test('durations over an hour and Czech distances are readable', () => {
  assert.equal(formatDuration(3_725_000), '01:02:05');
  assert.equal(formatDuration(-5), '00:00:00');
  assert.match(formatDistance(5250, 'cs-CZ'), /^5,25\skm$/);
});

test('step windows cover the whole run and end when it stops', () => {
  assert.deepEqual(stepWindowEnds(0, 150_000), [60_000, 120_000, 150_000]);
  assert.deepEqual(stepWindowEnds(1000, 1000), []);
  assert.deepEqual(stepWindowEnds(2000, 1000), []);
});

test('a location keeps GPS time and phone time apart', () => {
  const coords = {
    latitude: 49.2,
    longitude: 17.6,
    altitude: null,
    accuracy: 4,
    altitudeAccuracy: null,
    heading: null,
    speed: 2,
  };
  const stored = toTrackPoint({ coords, timestamp: 1000 }, 9000);
  assert.equal(stored.recordedAt, 1000);
  assert.equal(stored.receivedAt, 9000);
  assert.equal(stored.isMocked, null);
  assert.equal(toTrackPoint({ coords, timestamp: 1000, mocked: true }, 9000).isMocked, 1);
});
