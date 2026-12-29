import * as Location from 'expo-location';
import { Platform } from 'react-native';
import type { Activity } from './activities.ts';
import { recordingStore } from './deviceStore.ts';
import { hasLocationUpdates, startLocationUpdates, stopLocationUpdates } from './locationTask.ts';
import { backfillSteps, startMotionTracking, stopMotionTracking } from './motionTracking.ts';

type LocationProblem = 'locationDenied' | 'locationImprecise' | 'locationOff';

export type StartResult = 'started' | 'startedWithoutMotion' | LocationProblem;

async function checkLocationAccess(): Promise<LocationProblem | null> {
  const permission = await Location.requestForegroundPermissionsAsync();
  if (!permission.granted) return 'locationDenied';
  if (permission.android?.accuracy === 'coarse' || permission.ios?.accuracy === 'reduced') return 'locationImprecise';
  if (!(await Location.hasServicesEnabledAsync())) return 'locationOff';
  return null;
}

async function trackMotionIfPossible(recordingId: string): Promise<boolean> {
  try {
    return await startMotionTracking(recordingId);
  } catch {
    return false;
  }
}

export async function startRecording(activity: Activity): Promise<StartResult> {
  const problem = await checkLocationAccess();
  if (problem) return problem;

  const startedAt = Date.now();
  const id = `${startedAt}-${activity}`;
  recordingStore.start({ id, activity, platform: `${Platform.OS} ${Platform.Version}`, startedAt });
  try {
    await startLocationUpdates();
  } catch (error) {
    recordingStore.remove(id);
    throw error;
  }
  return (await trackMotionIfPossible(id)) ? 'started' : 'startedWithoutMotion';
}

export async function resumeInterruptedRecording(): Promise<void> {
  const recording = recordingStore.active();
  if (!recording) {
    await stopLocationUpdates();
    return;
  }
  if (!(await hasLocationUpdates())) await startLocationUpdates();
  await trackMotionIfPossible(recording.id);
}

export async function stopRecording(): Promise<void> {
  const recording = recordingStore.active();
  if (!recording) return;
  await stopLocationUpdates();
  stopMotionTracking();
  const stoppedAt = Date.now();
  recordingStore.stop(recording.id, stoppedAt);
  await backfillSteps(recording, stoppedAt);
}
