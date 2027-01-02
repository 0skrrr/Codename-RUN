import Toybox.Lang;
import Toybox.System;
import Toybox.WatchUi;

module Texts {
    const SECONDS_PER_MINUTE = 60;
    const SECONDS_PER_HOUR = 3600;
    const METERS_PER_KILOMETER = 1000.0;
    const METERS_PER_MILE = 1609.344;
    const SLOWEST_SHOWN_SPEED = 0.5;
    const NO_VALUE = "--";

    function withValue(template as ResourceId, value as Object) as String {
        return Lang.format(WatchUi.loadResource(template) as String, [value]);
    }

    function duration(seconds as Number) as String {
        var hours = seconds / SECONDS_PER_HOUR;
        var minutesAndSeconds = Lang.format("$1$:$2$", [
            ((seconds % SECONDS_PER_HOUR) / SECONDS_PER_MINUTE).format(hours == 0 ? "%d" : "%02d"),
            (seconds % SECONDS_PER_MINUTE).format("%02d"),
        ]);
        return hours == 0 ? minutesAndSeconds : hours + ":" + minutesAndSeconds;
    }

    function distance(meters as Decimal) as String {
        var template = usesMiles() ? Rez.Strings.Miles : Rez.Strings.Kilometers;
        return withValue(template, (meters / metersPerUnit()).format("%.2f"));
    }

    function pace(metersPerSecond as Float?) as String {
        var template = usesMiles() ? Rez.Strings.PacePerMile : Rez.Strings.PacePerKilometer;
        if (metersPerSecond == null || metersPerSecond < SLOWEST_SHOWN_SPEED) {
            return withValue(template, NO_VALUE);
        }
        return withValue(template, duration((metersPerUnit() / metersPerSecond).toNumber()));
    }

    function usesMiles() as Boolean {
        return System.getDeviceSettings().distanceUnits == System.UNIT_STATUTE;
    }

    function metersPerUnit() as Float {
        return usesMiles() ? METERS_PER_MILE : METERS_PER_KILOMETER;
    }
}
