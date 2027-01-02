import Toybox.Graphics;
import Toybox.Lang;
import Toybox.WatchUi;

class LinkView extends WatchUi.View {
    private var request as LinkRequest;

    function initialize(linkRequest as LinkRequest) {
        View.initialize();
        request = linkRequest;
    }

    function onShow() as Void {
        if (request.getState() != LinkRequest.STATE_LINKED) {
            request.start();
        }
    }

    function onHide() as Void {
        request.stop();
    }

    function onUpdate(dc as Dc) as Void {
        var screen = new TextScreen(dc);
        switch (request.getState()) {
            case LinkRequest.STATE_ASKING:
                screen.addText(Rez.Strings.LinkAsking, TextScreen.ROLE_MUTED);
                break;
            case LinkRequest.STATE_SHOWING_CODE:
                screen.addText(Rez.Strings.LinkEnterCode, TextScreen.ROLE_MUTED);
                screen.addLine(request.getCode(), TextScreen.ROLE_HEADLINE);
                screen.addText(Rez.Strings.LinkWhere, TextScreen.ROLE_MUTED);
                break;
            case LinkRequest.STATE_LINKED:
                screen.addText(Rez.Strings.LinkDone, TextScreen.ROLE_SUCCESS);
                screen.addLine(Account.playerName(), TextScreen.ROLE_HEADLINE);
                break;
            case LinkRequest.STATE_EXPIRED:
                screen.addText(Rez.Strings.LinkExpired, TextScreen.ROLE_WARNING);
                screen.addText(Rez.Strings.StartToRetry, TextScreen.ROLE_MUTED);
                break;
            case LinkRequest.STATE_UPDATE_REQUIRED:
                screen.addText(Rez.Strings.UpdateRequired, TextScreen.ROLE_WARNING);
                break;
            default:
                screen.addText(Rez.Strings.PhoneNeeded, TextScreen.ROLE_WARNING);
                screen.addText(Rez.Strings.StartToRetry, TextScreen.ROLE_MUTED);
                break;
        }
        screen.draw();
    }
}

class LinkInput extends WatchUi.BehaviorDelegate {
    private var request as LinkRequest;

    function initialize(linkRequest as LinkRequest) {
        BehaviorDelegate.initialize();
        request = linkRequest;
    }

    function onSelect() as Boolean {
        switch (request.getState()) {
            case LinkRequest.STATE_LINKED:
                WatchUi.popView(WatchUi.SLIDE_RIGHT);
                break;
            case LinkRequest.STATE_EXPIRED:
            case LinkRequest.STATE_OFFLINE:
                request.start();
                break;
            default:
                break;
        }
        return true;
    }
}
