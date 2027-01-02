import Toybox.Activity;
import Toybox.Application.Storage;
import Toybox.Lang;

class RunChoice {
    private const IS_RIDE_KEY = "isRide";
    private const IS_TRADE_ROUTE_KEY = "isTradeRoute";

    private var isRide as Boolean = Storage.getValue(IS_RIDE_KEY) == true;
    private var isTradeRoute as Boolean = Storage.getValue(IS_TRADE_ROUTE_KEY) == true;

    function toggleActivity() as Void {
        isRide = !isRide;
        Storage.setValue(IS_RIDE_KEY, isRide);
    }

    function toggleKind() as Void {
        isTradeRoute = !isTradeRoute;
        Storage.setValue(IS_TRADE_ROUTE_KEY, isTradeRoute);
    }

    function activity() as String {
        return isRide ? "ride" : "run";
    }

    function kind() as String {
        return isTradeRoute ? "tradeRoute" : "territory";
    }

    function sport() as Activity.Sport {
        return isRide ? Activity.SPORT_CYCLING : Activity.SPORT_RUNNING;
    }

    function activityText() as ResourceId {
        return isRide ? Rez.Strings.Ride : Rez.Strings.Run;
    }

    function kindText() as ResourceId {
        return isTradeRoute ? Rez.Strings.TradeRoute : Rez.Strings.Territory;
    }
}
