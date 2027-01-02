import Toybox.Lang;
import Toybox.WatchUi;

class ConfirmedAction extends WatchUi.ConfirmationDelegate {
    private var action as (Method() as Void);

    function initialize(confirmedAction as (Method() as Void)) {
        ConfirmationDelegate.initialize();
        action = confirmedAction;
    }

    function onResponse(response as Confirm) as Boolean {
        if (response == WatchUi.CONFIRM_YES) {
            action.invoke();
        }
        return true;
    }
}
