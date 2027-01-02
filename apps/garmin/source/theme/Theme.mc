import Toybox.Application.Storage;
import Toybox.Lang;
import Toybox.Math;
import Toybox.WatchUi;

module Theme {
    const BACKGROUND = "background";
    const TEXT = "text";
    const MUTED_TEXT = "mutedText";
    const ACCENT = "accent";
    const SUCCESS = "success";
    const WARNING = "warning";

    const THEME_KEY = "theme";
    const HEX_COLOR_LENGTH = 7;
    const HEX_BASE = 16;
    const MINIMUM_CONTRAST = 4.5;
    const FOREGROUNDS = [TEXT, MUTED_TEXT, ACCENT, SUCCESS, WARNING] as Array<String>;
    const BUILT_IN_COLORS =
        ({
            BACKGROUND => 0x000000,
            TEXT => 0xffffff,
            MUTED_TEXT => 0xaaaaaa,
            ACCENT => 0xffaa00,
            SUCCESS => 0x55ff00,
            WARNING => 0xff5500,
        }) as Dictionary<String, Number>;

    var activeColors as Dictionary<String, Number> = BUILT_IN_COLORS;

    function color(name as String) as Number {
        return activeColors[name] as Number;
    }

    function loadSaved() as Void {
        var saved = Storage.getValue(THEME_KEY) as Dictionary<String, Number>?;
        if (saved != null && hasEveryColor(saved)) {
            activeColors = saved;
        }
    }

    function apply(hexColors as Dictionary) as Void {
        var colors = readableColors(hexColors);
        if (colors == null) {
            return;
        }
        activeColors = colors;
        Storage.setValue(THEME_KEY, colors);
        WatchUi.requestUpdate();
    }

    function readableColors(hexColors as Dictionary) as Dictionary<String, Number>? {
        var background = parseColor(hexColors[BACKGROUND]);
        if (background == null) {
            return null;
        }
        var colors = ({ BACKGROUND => background }) as Dictionary<String, Number>;
        for (var i = 0; i < FOREGROUNDS.size(); i++) {
            var name = FOREGROUNDS[i];
            var foreground = parseColor(hexColors[name]);
            if (foreground == null || contrast(foreground, background) < MINIMUM_CONTRAST) {
                return null;
            }
            colors.put(name, foreground);
        }
        return colors;
    }

    function parseColor(text as Object?) as Number? {
        if (!(text instanceof String) || text.length() != HEX_COLOR_LENGTH) {
            return null;
        }
        var digits = text.substring(1, HEX_COLOR_LENGTH) as String;
        return digits.toNumberWithBase(HEX_BASE);
    }

    function contrast(first as Number, second as Number) as Decimal {
        var firstLuminance = luminance(first);
        var secondLuminance = luminance(second);
        var lighter = firstLuminance > secondLuminance ? firstLuminance : secondLuminance;
        var darker = firstLuminance > secondLuminance ? secondLuminance : firstLuminance;
        return (lighter + 0.05) / (darker + 0.05);
    }

    function luminance(rgb as Number) as Decimal {
        return (
            0.2126 * linearChannel((rgb >> 16) & 0xff) +
            0.7152 * linearChannel((rgb >> 8) & 0xff) +
            0.0722 * linearChannel(rgb & 0xff)
        );
    }

    function linearChannel(channel as Number) as Decimal {
        var share = channel / 255.0;
        return share <= 0.04045 ? share / 12.92 : Math.pow((share + 0.055) / 1.055, 2.4);
    }

    function hasEveryColor(colors as Dictionary<String, Number>) as Boolean {
        for (var i = 0; i < FOREGROUNDS.size(); i++) {
            if (!colors.hasKey(FOREGROUNDS[i])) {
                return false;
            }
        }
        return colors.hasKey(BACKGROUND);
    }
}
