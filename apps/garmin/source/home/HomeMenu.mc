import Toybox.Lang;
import Toybox.WatchUi;

module HomeMenu {
    function create(choice as RunChoice) as Menu2 {
        var menu = new WatchUi.Menu2({ :title => Rez.Strings.AppName });
        addItem(menu, Rez.Strings.Activity, choice.activityText(), :activity);
        addItem(menu, Rez.Strings.RunGoal, choice.kindText(), :kind);
        if (Account.isLinked()) {
            addLinkedItems(menu);
        } else {
            addItem(menu, Rez.Strings.LinkWatch, null, :link);
        }
        var refusedRuns = RunStore.refusedRunCount();
        if (refusedRuns > 0) {
            addItem(
                menu,
                Rez.Strings.DeleteRefused,
                Texts.withValue(Rez.Strings.RefusedRuns, refusedRuns),
                :deleteRefused
            );
        }
        addItem(menu, Rez.Strings.Version, Server.appVersion(), :version);
        return menu;
    }

    function addLinkedItems(menu as Menu2) as Void {
        if (RunResults.latestRunId() != null) {
            addItem(menu, Rez.Strings.LatestResult, null, :result);
        }
        var waitingRuns = RunStore.waitingRuns().size();
        if (waitingRuns > 0) {
            addItem(menu, Rez.Strings.SendNow, Texts.withValue(Rez.Strings.WaitingRuns, waitingRuns), :send);
        }
        addItem(menu, Rez.Strings.UnlinkWatch, Account.playerName(), :unlink);
    }

    function addItem(
        menu as Menu2,
        label as ResourceId,
        detail as String or ResourceId or Null,
        action as Symbol
    ) as Void {
        menu.addItem(new WatchUi.MenuItem(label, detail, action, null));
    }
}

class HomeMenuInput extends WatchUi.Menu2InputDelegate {
    private var choice as RunChoice;
    private var sync as RunSync;

    function initialize(runChoice as RunChoice, runSync as RunSync) {
        Menu2InputDelegate.initialize();
        choice = runChoice;
        sync = runSync;
    }

    function onSelect(item as MenuItem) as Void {
        switch (item.getId()) {
            case :activity:
                choice.toggleActivity();
                item.setSubLabel(choice.activityText());
                break;
            case :kind:
                choice.toggleKind();
                item.setSubLabel(choice.kindText());
                break;
            case :link:
                openLinking();
                break;
            case :result:
                WatchUi.switchToView(new ResultView(), new WatchUi.BehaviorDelegate(), WatchUi.SLIDE_LEFT);
                break;
            case :send:
                RunStore.allowRefusedRuns();
                sync.syncNow();
                WatchUi.popView(WatchUi.SLIDE_DOWN);
                break;
            case :unlink:
                confirm(Rez.Strings.ConfirmUnlink, method(:unlink));
                break;
            case :deleteRefused:
                confirm(Rez.Strings.ConfirmDeleteRefused, method(:deleteRefusedRuns));
                break;
            default:
                break;
        }
        WatchUi.requestUpdate();
    }

    function unlink() as Void {
        Account.unlink();
        RunResults.forget();
        WatchUi.popView(WatchUi.SLIDE_DOWN);
    }

    function deleteRefusedRuns() as Void {
        RunStore.deleteRefusedRuns();
        WatchUi.popView(WatchUi.SLIDE_DOWN);
    }

    private function openLinking() as Void {
        var request = new LinkRequest();
        WatchUi.switchToView(new LinkView(request), new LinkInput(request), WatchUi.SLIDE_LEFT);
    }

    private function confirm(question as ResourceId, action as (Method() as Void)) as Void {
        WatchUi.pushView(
            new WatchUi.Confirmation(WatchUi.loadResource(question) as String),
            new ConfirmedAction(action),
            WatchUi.SLIDE_LEFT
        );
    }
}
