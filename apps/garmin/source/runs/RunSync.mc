import Toybox.Lang;
import Toybox.Timer;
import Toybox.WatchUi;

class RunSync {
    private const RETRY_INTERVAL_MS = 30000;

    private var uploader as RunUploader;
    private var retryTimer as Timer.Timer = new Timer.Timer();
    private var isAskingForResult as Boolean = false;

    function initialize() {
        uploader = new RunUploader(method(:onUploadDone));
    }

    function isSending() as Boolean {
        return uploader.isBusy();
    }

    function start() as Void {
        syncNow();
        retryTimer.start(method(:syncNow), RETRY_INTERVAL_MS, true);
    }

    function stop() as Void {
        retryTimer.stop();
    }

    function syncNow() as Void {
        if (RunStore.nextRunToSend() != null) {
            uploader.start();
        } else {
            askForResult();
        }
        WatchUi.requestUpdate();
    }

    function onUploadDone() as Void {
        askForResult();
        WatchUi.requestUpdate();
    }

    function onResult(status as Number, answer as Server.Answer) as Void {
        isAskingForResult = false;
        if (status == Server.STATUS_OK && answer instanceof Dictionary && !"processing".equals(answer["status"])) {
            RunResults.save(answer);
        } else if (status == Server.STATUS_NOT_FOUND) {
            RunResults.forget();
        }
        WatchUi.requestUpdate();
    }

    private function askForResult() as Void {
        var runId = RunResults.latestRunId();
        if (runId == null || RunResults.latest() != null || isAskingForResult || !Account.isLinked()) {
            return;
        }
        isAskingForResult = true;
        Server.read("/v1/runs/" + runId + "/result", {}, Account.token(), method(:onResult));
    }
}
