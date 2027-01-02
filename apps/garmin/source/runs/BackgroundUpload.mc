import Toybox.Background;
import Toybox.Lang;
import Toybox.System;
import Toybox.Time;

(:background)
class BackgroundUpload extends System.ServiceDelegate {
    private static const INTERVAL_SECONDS = 900;

    private var uploader as RunUploader?;

    function initialize() {
        ServiceDelegate.initialize();
    }

    static function scheduleIfNeeded() as Void {
        if (RunStore.nextRunToSend() != null && Account.isLinked()) {
            Background.registerForTemporalEvent(new Time.Duration(INTERVAL_SECONDS));
        } else {
            cancel();
        }
    }

    static function cancel() as Void {
        Background.deleteTemporalEvent();
    }

    function onTemporalEvent() as Void {
        var newUploader = new RunUploader(method(:onDone));
        uploader = newUploader;
        newUploader.start();
    }

    function onDone() as Void {
        if (RunStore.nextRunToSend() == null) {
            cancel();
        }
        Background.exit(null);
    }
}
