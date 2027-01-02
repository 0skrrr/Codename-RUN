import Toybox.Attention;
import Toybox.Lang;

module Feedback {
    const VIBRATION_STRENGTH = 75;
    const SHORT_VIBRATION_MS = 250;
    const LONG_VIBRATION_MS = 800;

    function started() as Void {
        play(Attention.TONE_START, SHORT_VIBRATION_MS);
    }

    function paused() as Void {
        play(Attention.TONE_STOP, LONG_VIBRATION_MS);
    }

    function play(tone as Attention.Tone, vibrationMs as Number) as Void {
        if (Attention has :playTone) {
            Attention.playTone(tone);
        }
        if (Attention has :vibrate) {
            Attention.vibrate([new Attention.VibeProfile(VIBRATION_STRENGTH, vibrationMs)]);
        }
    }
}
