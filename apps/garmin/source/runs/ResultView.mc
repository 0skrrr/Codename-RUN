import Toybox.Graphics;
import Toybox.Lang;
import Toybox.WatchUi;

class ResultView extends WatchUi.View {
    function initialize() {
        View.initialize();
    }

    function onUpdate(dc as Dc) as Void {
        var screen = new TextScreen(dc);
        var result = RunResults.latest();
        if (result == null) {
            screen.addText(Rez.Strings.ResultProcessing, TextScreen.ROLE_MUTED);
        } else if ("counted".equals(result["status"])) {
            addCounted(screen, result);
        } else if ("held".equals(result["status"])) {
            screen.addText(Rez.Strings.ResultHeld, TextScreen.ROLE_WARNING);
        } else {
            screen.addText(Rez.Strings.ResultRejected, TextScreen.ROLE_WARNING);
            screen.addText(reasonText(result["reason"]), TextScreen.ROLE_MUTED);
        }
        screen.draw();
    }

    private function addCounted(screen as TextScreen, result as Dictionary) as Void {
        var newHexes = count(result, "claimedHexes") + count(result, "loopHexes") + count(result, "takenHexes");
        screen.addText(Rez.Strings.ResultCounted, TextScreen.ROLE_SUCCESS);
        if (result["tradeRouteId"] != null) {
            screen.addText(Rez.Strings.TradeRoute, TextScreen.ROLE_HEADLINE);
        } else {
            screen.addLine(newHexes.toString(), TextScreen.ROLE_NUMBER);
            screen.addText(Rez.Strings.NewHexes, TextScreen.ROLE_ACCENT);
        }
        addCount(screen, Rez.Strings.TakenHexes, count(result, "takenHexes"));
        addCount(screen, Rez.Strings.StrengthenedHexes, count(result, "strengthenedHexes"));
        addCount(screen, Rez.Strings.WeakenedHexes, count(result, "weakenedHexes"));
    }

    private function addCount(screen as TextScreen, template as ResourceId, value as Number) as Void {
        if (value > 0) {
            screen.addLine(Texts.withValue(template, value), TextScreen.ROLE_MUTED);
        }
    }

    private function count(result as Dictionary, field as String) as Number {
        var value = result[field];
        return value instanceof Number ? value : 0;
    }

    private function reasonText(reason as Object?) as ResourceId {
        if ("tooShort".equals(reason)) {
            return Rez.Strings.ReasonTooShort;
        }
        if ("tooFast".equals(reason)) {
            return Rez.Strings.ReasonTooFast;
        }
        if ("noUsablePoints".equals(reason)) {
            return Rez.Strings.ReasonNoUsablePoints;
        }
        if ("accountRequired".equals(reason)) {
            return Rez.Strings.ReasonAccountRequired;
        }
        return Rez.Strings.ReasonOther;
    }
}
