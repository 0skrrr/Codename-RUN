import Toybox.Graphics;
import Toybox.Lang;
import Toybox.Math;
import Toybox.WatchUi;

class TextScreen {
    enum Role {
        ROLE_TEXT,
        ROLE_MUTED,
        ROLE_HEADLINE,
        ROLE_NUMBER,
        ROLE_ACCENT,
        ROLE_SUCCESS,
        ROLE_WARNING,
    }

    private const EDGE_MARGIN_SHARE = 0.06;
    private const LINE_BREAK = "\n";

    private var dc as Dc;
    private var lines as Array<String> = [] as Array<String>;
    private var roles as Array<Role> = [] as Array<Role>;

    function initialize(drawContext as Dc) {
        dc = drawContext;
    }

    function addText(text as ResourceId, role as Role) as Void {
        addLine(WatchUi.loadResource(text) as String, role);
    }

    function addLine(line as String?, role as Role) as Void {
        if (line == null) {
            return;
        }
        var rest = line as String;
        var breakAt = rest.find(LINE_BREAK);
        while (breakAt != null) {
            lines.add(rest.substring(0, breakAt) as String);
            roles.add(role);
            rest = rest.substring(breakAt + 1, rest.length()) as String;
            breakAt = rest.find(LINE_BREAK);
        }
        lines.add(rest);
        roles.add(role);
    }

    function draw() as Void {
        var background = Theme.color(Theme.BACKGROUND);
        dc.setColor(Theme.color(Theme.TEXT), background);
        dc.clear();
        var y = (dc.getHeight() - totalHeight()) / 2;
        for (var i = 0; i < lines.size(); i++) {
            y += drawLine(lines[i], roles[i], y);
        }
    }

    private function drawLine(line as String, role as Role, top as Number) as Number {
        var lineHeight = dc.getFontHeight(fontsFor(role)[0]);
        var middle = top + lineHeight / 2;
        var font = widestFont(line, fontsFor(role), widthAt(middle, lineHeight));
        dc.setColor(colorFor(role), Graphics.COLOR_TRANSPARENT);
        dc.drawText(
            dc.getWidth() / 2,
            middle,
            font,
            line,
            Graphics.TEXT_JUSTIFY_CENTER | Graphics.TEXT_JUSTIFY_VCENTER
        );
        return lineHeight;
    }

    private function totalHeight() as Number {
        var height = 0;
        for (var i = 0; i < roles.size(); i++) {
            height += dc.getFontHeight(fontsFor(roles[i])[0]);
        }
        return height;
    }

    private function widestFont(line as String, fonts as Array<FontDefinition>, width as Number) as FontDefinition {
        for (var i = 0; i < fonts.size(); i++) {
            if (dc.getTextWidthInPixels(line, fonts[i]) <= width) {
                return fonts[i];
            }
        }
        return fonts[fonts.size() - 1];
    }

    private function widthAt(middle as Number, lineHeight as Number) as Number {
        var radius = dc.getHeight() / 2.0;
        var fromCenter = (middle - radius).abs() + lineHeight / 4.0;
        if (fromCenter >= radius) {
            return 0;
        }
        var halfWidth = Math.sqrt(radius * radius - fromCenter * fromCenter) - radius * EDGE_MARGIN_SHARE;
        return (2 * halfWidth).toNumber();
    }

    private function fontsFor(role as Role) as Array<FontDefinition> {
        switch (role) {
            case ROLE_NUMBER:
                return (
                    [Graphics.FONT_NUMBER_MEDIUM, Graphics.FONT_NUMBER_MILD, Graphics.FONT_MEDIUM] as
                    Array<FontDefinition>
                );
            case ROLE_HEADLINE:
                return (
                    [Graphics.FONT_LARGE, Graphics.FONT_MEDIUM, Graphics.FONT_SMALL, Graphics.FONT_XTINY] as
                    Array<FontDefinition>
                );
            case ROLE_MUTED:
                return [Graphics.FONT_TINY, Graphics.FONT_XTINY] as Array<FontDefinition>;
            default:
                return [Graphics.FONT_SMALL, Graphics.FONT_TINY, Graphics.FONT_XTINY] as Array<FontDefinition>;
        }
    }

    private function colorFor(role as Role) as Number {
        switch (role) {
            case ROLE_MUTED:
                return Theme.color(Theme.MUTED_TEXT);
            case ROLE_ACCENT:
                return Theme.color(Theme.ACCENT);
            case ROLE_SUCCESS:
                return Theme.color(Theme.SUCCESS);
            case ROLE_WARNING:
                return Theme.color(Theme.WARNING);
            default:
                return Theme.color(Theme.TEXT);
        }
    }
}
