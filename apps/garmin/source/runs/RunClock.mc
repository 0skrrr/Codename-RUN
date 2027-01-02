import Toybox.Lang;
import Toybox.System;
import Toybox.Time;

class RunClock {
    private const MILLISECONDS_PER_SECOND = 1000;

    private var startedAtSeconds as Number = Time.now().value();
    private var startedAtTimer as Number = System.getTimer();

    function nowSeconds() as Number {
        return startedAtSeconds + (System.getTimer() - startedAtTimer) / MILLISECONDS_PER_SECOND;
    }
}
