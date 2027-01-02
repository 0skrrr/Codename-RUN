import Toybox.Activity;
import Toybox.Graphics;
import Toybox.Lang;
import Toybox.Timer;
import Toybox.WatchUi;

class RunView extends WatchUi.View {
    private const REFRESH_INTERVAL_MS = 1000;
    private const MILLISECONDS_PER_SECOND = 1000;

    private var recorder as RunRecorder;
    private var refreshTimer as Timer.Timer = new Timer.Timer();

    function initialize(runRecorder as RunRecorder) {
        View.initialize();
        recorder = runRecorder;
    }

    function onShow() as Void {
        refreshTimer.start(method(:refresh), REFRESH_INTERVAL_MS, true);
    }

    function onHide() as Void {
        refreshTimer.stop();
    }

    function refresh() as Void {
        WatchUi.requestUpdate();
    }

    function onUpdate(dc as Dc) as Void {
        var info = Activity.getActivityInfo();
        var timerTime = info == null ? null : info.timerTime;
        var distance = info == null ? null : info.elapsedDistance;
        var screen = new TextScreen(dc);
        addStatus(screen);
        screen.addLine(
            Texts.duration((timerTime == null ? 0 : timerTime) / MILLISECONDS_PER_SECOND),
            TextScreen.ROLE_NUMBER
        );
        screen.addLine(Texts.distance(distance == null ? 0.0 : distance), TextScreen.ROLE_HEADLINE);
        screen.addLine(Texts.pace(info == null ? null : info.currentSpeed), TextScreen.ROLE_TEXT);
        if (recorder.isTrackCutShort()) {
            screen.addText(Rez.Strings.StorageFull, TextScreen.ROLE_WARNING);
        }
        screen.draw();
    }

    private function addStatus(screen as TextScreen) as Void {
        if (recorder.getState() == RunRecorder.STATE_PAUSED) {
            screen.addText(Rez.Strings.Paused, TextScreen.ROLE_WARNING);
        } else if (!recorder.hasGoodGps()) {
            screen.addText(Rez.Strings.SearchingGps, TextScreen.ROLE_WARNING);
        } else {
            screen.addText(Rez.Strings.Recording, TextScreen.ROLE_SUCCESS);
        }
    }
}

class RunInput extends WatchUi.BehaviorDelegate {
    private var recorder as RunRecorder;

    function initialize(runRecorder as RunRecorder) {
        BehaviorDelegate.initialize();
        recorder = runRecorder;
    }

    function onKey(keyEvent as KeyEvent) as Boolean {
        if (keyEvent.getKey() != WatchUi.KEY_ENTER) {
            return false;
        }
        pauseAndAsk();
        return true;
    }

    function onBack() as Boolean {
        if (recorder.getState() == RunRecorder.STATE_PAUSED) {
            pauseAndAsk();
        }
        return true;
    }

    private function pauseAndAsk() as Void {
        if (recorder.getState() == RunRecorder.STATE_RUNNING) {
            recorder.pause();
            Feedback.paused();
        }
        WatchUi.pushView(PauseMenu.create(), new PauseMenuInput(recorder), WatchUi.SLIDE_UP);
    }
}
