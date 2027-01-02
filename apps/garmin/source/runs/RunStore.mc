import Toybox.Application;
import Toybox.Application.Storage;
import Toybox.Lang;

(:background)
typedef StoredRun as Dictionary<String, Application.PropertyValueType>;

(:background)
module RunStore {
    const ACTIVE_RUN_KEY = "activeRun";
    const WAITING_RUNS_KEY = "waitingRuns";

    const RUN_ID = "runId";
    const STARTED_AT = "startedAtSeconds";
    const FINISHED_AT = "finishedAtSeconds";
    const SEGMENTS = "segments";
    const ACTIVITY = "activity";
    const RUN_KIND = "kind";
    const PART_COUNT = "partCount";
    const SENT_PARTS = "sentParts";
    const STORED_BYTES = "storedBytes";
    const IS_REFUSED = "isRefused";
    const APP_VERSION = "appVersion";

    function activeRun() as StoredRun? {
        return Storage.getValue(ACTIVE_RUN_KEY) as StoredRun?;
    }

    function saveActiveRun(run as StoredRun) as Void {
        Storage.setValue(ACTIVE_RUN_KEY, run);
    }

    function savePart(run as StoredRun, partIndex as Number, track as ByteArray) as Void {
        Storage.setValue(partKey(run, partIndex), track);
    }

    function readPart(run as StoredRun, partIndex as Number) as ByteArray? {
        return Storage.getValue(partKey(run, partIndex)) as ByteArray?;
    }

    function discardActiveRun() as Void {
        var run = activeRun();
        if (run != null) {
            deleteParts(run);
            Storage.deleteValue(ACTIVE_RUN_KEY);
        }
    }

    function moveActiveRunToWaiting() as Void {
        var run = activeRun();
        if (run == null) {
            return;
        }
        if ((run[PART_COUNT] as Number) > 0) {
            var runs = waitingRuns();
            runs.add(run);
            saveWaitingRuns(runs);
        }
        Storage.deleteValue(ACTIVE_RUN_KEY);
    }

    function waitingRuns() as Array<StoredRun> {
        var runs = Storage.getValue(WAITING_RUNS_KEY) as Array<StoredRun>?;
        return runs == null ? [] as Array<StoredRun> : runs;
    }

    function nextRunToSend() as StoredRun? {
        var runs = waitingRuns();
        for (var i = 0; i < runs.size(); i++) {
            if (!(runs[i][IS_REFUSED] as Boolean)) {
                return runs[i];
            }
        }
        return null;
    }

    function refusedRunCount() as Number {
        var count = 0;
        var runs = waitingRuns();
        for (var i = 0; i < runs.size(); i++) {
            if (runs[i][IS_REFUSED] as Boolean) {
                count += 1;
            }
        }
        return count;
    }

    function allowRefusedRuns() as Void {
        var runs = waitingRuns();
        for (var i = 0; i < runs.size(); i++) {
            runs[i].put(IS_REFUSED, false);
        }
        saveWaitingRuns(runs);
    }

    function deleteRefusedRuns() as Void {
        var runs = waitingRuns();
        for (var i = 0; i < runs.size(); i++) {
            if (runs[i][IS_REFUSED] as Boolean) {
                deleteWaitingRun(runs[i]);
            }
        }
    }

    function saveWaitingRun(run as StoredRun) as Void {
        var runs = waitingRuns();
        for (var i = 0; i < runs.size(); i++) {
            if (isSameRun(runs[i], run)) {
                runs[i] = run;
            }
        }
        saveWaitingRuns(runs);
    }

    function deleteWaitingRun(run as StoredRun) as Void {
        var remaining = [] as Array<StoredRun>;
        var runs = waitingRuns();
        for (var i = 0; i < runs.size(); i++) {
            if (!isSameRun(runs[i], run)) {
                remaining.add(runs[i]);
            }
        }
        saveWaitingRuns(remaining);
        deleteParts(run);
    }

    function storedBytes() as Number {
        var bytes = 0;
        var runs = waitingRuns();
        for (var i = 0; i < runs.size(); i++) {
            bytes += runs[i][STORED_BYTES] as Number;
        }
        return bytes;
    }

    function saveWaitingRuns(runs as Array<StoredRun>) as Void {
        Storage.setValue(WAITING_RUNS_KEY, runs as Array<Application.PropertyValueType>);
    }

    function deleteParts(run as StoredRun) as Void {
        for (var i = 0; i < (run[PART_COUNT] as Number); i++) {
            Storage.deleteValue(partKey(run, i));
        }
    }

    function isSameRun(first as StoredRun, second as StoredRun) as Boolean {
        return (first[RUN_ID] as String).equals(second[RUN_ID] as String);
    }

    function partKey(run as StoredRun, partIndex as Number) as String {
        return "part." + (run[RUN_ID] as String) + "." + partIndex;
    }
}
