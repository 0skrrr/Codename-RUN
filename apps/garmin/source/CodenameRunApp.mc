import Toybox.Application;
import Toybox.Lang;
import Toybox.System;
import Toybox.WatchUi;

(:background)
class CodenameRunApp extends Application.AppBase {
    private var recorder as RunRecorder?;

    function initialize() {
        AppBase.initialize();
    }

    function getInitialView() as [Views] or [Views, InputDelegates] {
        Server.rememberAppVersion(WatchUi.loadResource(Rez.Strings.AppVersion) as String);
        BackgroundUpload.cancel();
        RunStore.moveActiveRunToWaiting();
        Theme.loadSaved();
        LiveSettings.refresh();
        var newRecorder = new RunRecorder();
        recorder = newRecorder;
        var choice = new RunChoice();
        var sync = new RunSync();
        return [new HomeView(newRecorder, choice, sync), new HomeInput(newRecorder, choice, sync)];
    }

    function getServiceDelegate() as [System.ServiceDelegate] {
        return [new BackgroundUpload()];
    }

    function onStop(state as Dictionary?) as Void {
        var activeRecorder = recorder;
        if (activeRecorder == null) {
            return;
        }
        if (activeRecorder.getState() != RunRecorder.STATE_READY) {
            activeRecorder.finish();
        }
        activeRecorder.stopGps();
        BackgroundUpload.scheduleIfNeeded();
    }
}
