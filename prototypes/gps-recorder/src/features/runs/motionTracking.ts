import * as Location from 'expo-location';
import { Pedometer } from 'expo-sensors';
import { Platform } from 'react-native';
import { recordingStore } from './deviceStore.ts';
import type { Recording } from './recordingStore.ts';
import { stepWindowEnds } from './stepWindows.ts';

let subscriptions: { remove: () => void }[] = [];

function watchSteps(recordingId: string): void {
  const stepsBefore = recordingStore.steps(recordingId).at(-1)?.totalSteps ?? 0;
  subscriptions.push(
    Pedometer.watchStepCount(({ steps }) => {
      recordingStore.addSteps(recordingId, { measuredAt: Date.now(), totalSteps: stepsBefore + steps });
    }),
  );
}

async function watchMotion(recordingId: string): Promise<void> {
  subscriptions.push(
    await Location.watchMotionActivityAsync(({ activities, timestamp }) => {
      recordingStore.addMotion(recordingId, { measuredAt: timestamp, detected: JSON.stringify(activities) });
    }),
  );
}

export async function startMotionTracking(recordingId: string): Promise<boolean> {
  stopMotionTracking();
  const { granted } = await Pedometer.requestPermissionsAsync();
  if (!granted) return false;
  if (Platform.OS === 'android' && (await Pedometer.isAvailableAsync())) watchSteps(recordingId);
  await watchMotion(recordingId);
  return true;
}

export function stopMotionTracking(): void {
  for (const subscription of subscriptions) subscription.remove();
  subscriptions = [];
}

export async function backfillSteps(recording: Recording, stoppedAt: number): Promise<void> {
  if (Platform.OS !== 'ios' || !(await Pedometer.isAvailableAsync())) return;
  const { granted } = await Pedometer.getPermissionsAsync();
  if (!granted) return;
  const start = new Date(recording.startedAt);
  for (const measuredAt of stepWindowEnds(recording.startedAt, stoppedAt)) {
    const { steps } = await Pedometer.getStepCountAsync(start, new Date(measuredAt));
    recordingStore.addSteps(recording.id, { measuredAt, totalSteps: steps });
  }
}
