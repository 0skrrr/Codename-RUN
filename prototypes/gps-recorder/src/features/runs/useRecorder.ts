import { useCallback, useEffect, useState } from 'react';
import type { Activity } from './activities.ts';
import { recordingStore } from './deviceStore.ts';
import { resumeInterruptedRecording, startRecording, stopRecording } from './recorder.ts';
import type { StartResult } from './recorder.ts';
import type { Recording } from './recordingStore.ts';
import { clearExports, shareRecording } from './shareRecording.ts';

const REFRESH_INTERVAL_MS = 2000;

export type RecorderProblem = Exclude<StartResult, 'started'> | 'unexpected';

export function useRecorder() {
  const [active, setActive] = useState<Recording | null>(() => recordingStore.active());
  const [finished, setFinished] = useState<Recording[]>(() => recordingStore.finished());
  const [problem, setProblem] = useState<RecorderProblem | null>(null);
  const [isBusy, setIsBusy] = useState(false);
  const [now, setNow] = useState(() => Date.now());

  const run = useCallback(async (action: () => Promise<StartResult | void>) => {
    setIsBusy(true);
    setProblem(null);
    try {
      const result = await action();
      if (result && result !== 'started') setProblem(result);
    } catch {
      setProblem('unexpected');
    } finally {
      setActive(recordingStore.active());
      setFinished(recordingStore.finished());
      setNow(Date.now());
      setIsBusy(false);
    }
  }, []);

  useEffect(() => {
    void run(resumeInterruptedRecording);
  }, [run]);

  useEffect(() => {
    if (!active) return undefined;
    const timer = setInterval(() => setNow(Date.now()), REFRESH_INTERVAL_MS);
    return () => clearInterval(timer);
  }, [active]);

  const start = useCallback((activity: Activity) => run(() => startRecording(activity)), [run]);
  const stop = useCallback(() => run(stopRecording), [run]);
  const share = useCallback((recording: Recording) => run(() => shareRecording(recording)), [run]);
  const remove = useCallback(
    (recording: Recording) =>
      run(async () => {
        recordingStore.remove(recording.id);
        clearExports();
      }),
    [run],
  );

  return { active, finished, problem, isBusy, now, start, stop, share, remove };
}
