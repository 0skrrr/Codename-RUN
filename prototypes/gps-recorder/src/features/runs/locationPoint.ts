import type { LocationObject } from 'expo-location';
import type { TrackPoint } from './recordingStore.ts';

function toMockedFlag(mocked: boolean | undefined): number | null {
  if (mocked === undefined) return null;
  return mocked ? 1 : 0;
}

export function toTrackPoint(location: LocationObject, receivedAt: number): TrackPoint {
  const { coords } = location;
  return {
    recordedAt: location.timestamp,
    receivedAt,
    latitude: coords.latitude,
    longitude: coords.longitude,
    accuracy: coords.accuracy,
    altitude: coords.altitude,
    altitudeAccuracy: coords.altitudeAccuracy,
    speed: coords.speed,
    heading: coords.heading,
    isMocked: toMockedFlag(location.mocked),
  };
}
