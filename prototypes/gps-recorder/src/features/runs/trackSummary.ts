import type { StepSample, TrackPoint } from './recordingStore.ts';

const EARTH_RADIUS_METERS = 6_371_000;
const MAX_ACCURACY_METERS = 50;

export interface TrackSummary {
  pointCount: number;
  distanceMeters: number;
  longestGapMs: number;
  mockedPointCount: number;
  totalSteps: number;
}

type Position = Pick<TrackPoint, 'latitude' | 'longitude'>;

function toRadians(degrees: number): number {
  return (degrees * Math.PI) / 180;
}

export function distanceBetween(from: Position, to: Position): number {
  const latitudeDelta = toRadians(to.latitude - from.latitude);
  const longitudeDelta = toRadians(to.longitude - from.longitude);
  const haversine =
    Math.sin(latitudeDelta / 2) ** 2 +
    Math.cos(toRadians(from.latitude)) * Math.cos(toRadians(to.latitude)) * Math.sin(longitudeDelta / 2) ** 2;
  return 2 * EARTH_RADIUS_METERS * Math.asin(Math.min(1, Math.sqrt(haversine)));
}

function isAccurate(point: TrackPoint): boolean {
  return point.accuracy !== null && point.accuracy <= MAX_ACCURACY_METERS;
}

function measurePairs<Item>(items: Item[], measure: (previous: Item, current: Item) => number): number[] {
  return items.slice(1).map((current, index) => measure(items[index] as Item, current));
}

export function summarizeTrack(points: TrackPoint[], steps: StepSample[]): TrackSummary {
  const distances = measurePairs(points.filter(isAccurate), distanceBetween);
  const gaps = measurePairs(points, (previous, current) => current.recordedAt - previous.recordedAt);

  return {
    pointCount: points.length,
    distanceMeters: distances.reduce((total, distance) => total + distance, 0),
    longestGapMs: gaps.reduce((longest, gap) => Math.max(longest, gap), 0),
    mockedPointCount: points.filter((point) => point.isMocked === 1).length,
    totalSteps: steps.at(-1)?.totalSteps ?? 0,
  };
}
