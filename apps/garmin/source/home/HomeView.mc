import Toybox.Graphics;
import Toybox.Lang;
import Toybox.WatchUi;

class HomeView extends WatchUi.View {
    private var recorder as RunRecorder;
    private var choice as RunChoice;
    private var sync as RunSync;

    function initialize(runRecorder as RunRecorder, runChoice as RunChoice, runSync as RunSync) {
        View.initialize();
        recorder = runRecorder;
        choice = runChoice;
        sync = runSync;
    }

    function onShow() as Void {
        recorder.startGps();
        sync.start();
    }

    function onHide() as Void {
        sync.stop();
    }

    function onUpdate(dc as Dc) as Void {
        var screen = new TextScreen(dc);
        screen.addLine(Account.playerName(), TextScreen.ROLE_MUTED);
        screen.addText(choice.activityText(), TextScreen.ROLE_HEADLINE);
        screen.addText(choice.kindText(), TextScreen.ROLE_ACCENT);
        addReadiness(screen);
        addRunStatus(screen);
        screen.draw();
    }

    private function addReadiness(screen as TextScreen) as Void {
        var notice = LiveSettings.notice();
        if (notice != null) {
            screen.addLine(notice, TextScreen.ROLE_WARNING);
        }
        if (!LiveSettings.canRecord()) {
            return;
        }
        if (recorder.hasGoodGps()) {
            screen.addText(Rez.Strings.PressStart, TextScreen.ROLE_SUCCESS);
        } else {
            screen.addText(Rez.Strings.SearchingGps, TextScreen.ROLE_WARNING);
        }
    }

    private function addRunStatus(screen as TextScreen) as Void {
        var waitingRuns = RunStore.waitingRuns().size();
        if (!Account.isLinked()) {
            screen.addText(Rez.Strings.NotLinked, TextScreen.ROLE_MUTED);
        } else if (sync.isSending()) {
            screen.addText(Rez.Strings.Sending, TextScreen.ROLE_MUTED);
        } else if (waitingRuns > 0) {
            screen.addLine(Texts.withValue(Rez.Strings.WaitingRuns, waitingRuns), TextScreen.ROLE_MUTED);
        }
    }
}

class HomeInput extends WatchUi.BehaviorDelegate {
    private var recorder as RunRecorder;
    private var choice as RunChoice;
    private var sync as RunSync;

    function initialize(runRecorder as RunRecorder, runChoice as RunChoice, runSync as RunSync) {
        BehaviorDelegate.initialize();
        recorder = runRecorder;
        choice = runChoice;
        sync = runSync;
    }

    function onKey(keyEvent as KeyEvent) as Boolean {
        if (keyEvent.getKey() != WatchUi.KEY_ENTER) {
            return false;
        }
        if (LiveSettings.canRecord()) {
            recorder.start(choice);
            Feedback.started();
            WatchUi.pushView(new RunView(recorder), new RunInput(recorder), WatchUi.SLIDE_LEFT);
        }
        return true;
    }

    function onNextPage() as Boolean {
        return openMenu();
    }

    function onPreviousPage() as Boolean {
        return openMenu();
    }

    function onMenu() as Boolean {
        return openMenu();
    }

    function onTap(clickEvent as ClickEvent) as Boolean {
        return openMenu();
    }

    private function openMenu() as Boolean {
        WatchUi.pushView(HomeMenu.create(choice), new HomeMenuInput(choice, sync), WatchUi.SLIDE_UP);
        return true;
    }
}
