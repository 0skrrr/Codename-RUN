import Toybox.Lang;
import Toybox.WatchUi;

module PauseMenu {
    function create() as Menu2 {
        var menu = new WatchUi.Menu2({ :title => Rez.Strings.Paused });
        menu.addItem(new WatchUi.MenuItem(Rez.Strings.Resume, null, :resume, null));
        menu.addItem(new WatchUi.MenuItem(Rez.Strings.Finish, null, :finish, null));
        menu.addItem(new WatchUi.MenuItem(Rez.Strings.Discard, null, :discard, null));
        return menu;
    }
}

class PauseMenuInput extends WatchUi.Menu2InputDelegate {
    private var recorder as RunRecorder;

    function initialize(runRecorder as RunRecorder) {
        Menu2InputDelegate.initialize();
        recorder = runRecorder;
    }

    function onSelect(item as MenuItem) as Void {
        switch (item.getId()) {
            case :resume:
                recorder.resume();
                Feedback.started();
                WatchUi.popView(WatchUi.SLIDE_DOWN);
                break;
            case :finish:
                recorder.finish();
                leaveRun();
                break;
            case :discard:
                WatchUi.pushView(
                    new WatchUi.Confirmation(WatchUi.loadResource(Rez.Strings.ConfirmDiscard) as String),
                    new ConfirmedAction(method(:discard)),
                    WatchUi.SLIDE_LEFT
                );
                break;
            default:
                break;
        }
    }

    function discard() as Void {
        recorder.discard();
        leaveRun();
    }

    private function leaveRun() as Void {
        WatchUi.popView(WatchUi.SLIDE_DOWN);
        WatchUi.popView(WatchUi.SLIDE_RIGHT);
    }
}
