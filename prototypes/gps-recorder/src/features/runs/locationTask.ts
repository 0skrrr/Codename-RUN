import * as Location from 'expo-location';
import * as TaskManager from 'expo-task-manager';
import { t } from '../../shared/i18n.ts';
import { recordingStore } from './deviceStore.ts';
import { toTrackPoint } from './locationPoint.ts';

const LOCATION_TASK = 'run-location';
const UPDATE_INTERVAL_MS = 1000;

export function registerLocationTask(): void {
  TaskManager.defineTask<{ locations: Location.LocationObject[] }>(LOCATION_TASK, async ({ data, error }) => {
    if (error) return;
    const recording = recordingStore.active();
    if (!recording) return;
    const receivedAt = Date.now();
    recordingStore.addPoints(
      recording.id,
      data.locations.map((location) => toTrackPoint(location, receivedAt)),
    );
  });
}

export async function startLocationUpdates(): Promise<void> {
  await Location.startLocationUpdatesAsync(LOCATION_TASK, {
    accuracy: Location.Accuracy.BestForNavigation,
    timeInterval: UPDATE_INTERVAL_MS,
    distanceInterval: 0,
    activityType: Location.ActivityType.Fitness,
    pausesUpdatesAutomatically: false,
    showsBackgroundLocationIndicator: true,
    foregroundService: {
      notificationTitle: t('gpsRecorder.notification.title'),
      notificationBody: t('gpsRecorder.notification.body'),
      killServiceOnDestroy: false,
    },
  });
}

export function hasLocationUpdates(): Promise<boolean> {
  return Location.hasStartedLocationUpdatesAsync(LOCATION_TASK);
}

export async function stopLocationUpdates(): Promise<void> {
  if (await hasLocationUpdates()) await Location.stopLocationUpdatesAsync(LOCATION_TASK);
}
