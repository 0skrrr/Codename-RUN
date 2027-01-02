import Toybox.Lang;
import Toybox.Timer;
import Toybox.WatchUi;

class LinkRequest {
    enum State {
        STATE_ASKING,
        STATE_SHOWING_CODE,
        STATE_LINKED,
        STATE_EXPIRED,
        STATE_OFFLINE,
        STATE_UPDATE_REQUIRED,
    }

    private const LINKS_PATH = "/v1/watch-links";
    private const CLAIM_PATH = "/v1/watch-links/claim";
    private const CLAIM_INTERVAL_MS = 4000;

    private var state as State = STATE_ASKING;
    private var code as String = "";
    private var linkSecret as String = "";
    private var claimTimer as Timer.Timer = new Timer.Timer();
    private var isStopped as Boolean = false;

    function getState() as State {
        return state;
    }

    function getCode() as String {
        return code;
    }

    function start() as Void {
        isStopped = false;
        changeState(STATE_ASKING);
        Server.create(LINKS_PATH, {}, null, method(:onCode));
    }

    function stop() as Void {
        isStopped = true;
        claimTimer.stop();
    }

    function onCode(status as Number, answer as Server.Answer) as Void {
        if (isStopped) {
            return;
        }
        if (!(answer instanceof Dictionary) || status < Server.STATUS_OK || status >= Server.STATUS_BAD_REQUEST) {
            changeState(status == Server.STATUS_UPDATE_REQUIRED ? STATE_UPDATE_REQUIRED : STATE_OFFLINE);
            return;
        }
        code = answer["code"] as String;
        linkSecret = answer["linkSecret"] as String;
        changeState(STATE_SHOWING_CODE);
        claimSoon();
    }

    function claim() as Void {
        Server.create(CLAIM_PATH, { "linkSecret" => linkSecret }, null, method(:onClaim));
    }

    function onClaim(status as Number, answer as Server.Answer) as Void {
        if (isStopped) {
            return;
        }
        if (status == Server.STATUS_OK && answer instanceof Dictionary) {
            Account.link(answer["token"] as String, answer["playerName"] as String?);
            changeState(STATE_LINKED);
        } else if (status == Server.STATUS_GONE || status == Server.STATUS_NOT_FOUND) {
            changeState(STATE_EXPIRED);
        } else {
            claimSoon();
        }
    }

    private function claimSoon() as Void {
        claimTimer.start(method(:claim), CLAIM_INTERVAL_MS, false);
    }

    private function changeState(newState as State) as Void {
        state = newState;
        WatchUi.requestUpdate();
    }
}
