import Toybox.Graphics;
import Toybox.Lang;
import Toybox.WatchUi;

class VersionView extends WatchUi.View {
    function initialize() {
        View.initialize();
    }

    function onUpdate(dc as Dc) as Void {
        dc.setColor(Graphics.COLOR_WHITE, Graphics.COLOR_BLACK);
        dc.clear();
        dc.drawText(
            dc.getWidth() / 2,
            dc.getHeight() / 2,
            Graphics.FONT_SMALL,
            screenText(),
            Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER
        );
    }

    private function screenText() as String {
        var name = WatchUi.loadResource(Rez.Strings.AppName) as String;
        var versionTemplate = WatchUi.loadResource(Rez.Strings.Version) as String;
        var version = WatchUi.loadResource(Rez.Strings.AppVersion) as String;
        return name + "\n" + Lang.format(versionTemplate, [version]);
    }
}
