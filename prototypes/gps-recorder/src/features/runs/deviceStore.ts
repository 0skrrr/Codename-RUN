import { openDatabaseSync } from 'expo-sqlite';
import { createRecordingStore } from './recordingStore.ts';

const DATABASE_NAME = 'recordings.db';

export const recordingStore = createRecordingStore(openDatabaseSync(DATABASE_NAME));
