import { Directory, File, Paths } from 'expo-file-system';
import * as Sharing from 'expo-sharing';
import { recordingStore } from './deviceStore.ts';
import { buildExport } from './recordingExport.ts';
import type { Recording } from './recordingStore.ts';

const exportDirectory = new Directory(Paths.cache, 'exports');

export function clearExports(): void {
  if (exportDirectory.exists) exportDirectory.delete();
}

export async function shareRecording(recording: Recording): Promise<void> {
  clearExports();
  exportDirectory.create();
  const file = new File(exportDirectory, `run-${recording.id}.json`);
  file.create();
  file.write(buildExport(recordingStore, recording));
  await Sharing.shareAsync(file.uri, { mimeType: 'application/json', UTI: 'public.json' });
}
