import Toybox.Application;
import Toybox.Application.Storage;
import Toybox.Lang;
import Toybox.System;
import Toybox.WatchUi;

(:background)
module LiveSettings {
    const SETTINGS_PATH = "/v1/app-config/watch";
    const SETTINGS_KEY = "liveSettings";
    const SUPPORTED_FORMAT_VERSION = 1;
    const IS_WATCH_ENABLED = "isWatchEnabled";
    const IS_RECORDING_ENABLED = "isRecordingEnabled";
    const IS_MAINTENANCE_ON = "isMaintenanceOn";

    function refresh() as Void {
        Server.read(SETTINGS_PATH, {}, null, new Lang.Method(LiveSettings, :onSettings));
    }

    function onSettings(status as Number, answer as Server.Answer) as Void {
        if (status != Server.STATUS_OK || !(answer instanceof Dictionary)) {
            return;
        }
        if (answer["formatVersion"] != SUPPORTED_FORMAT_VERSION) {
            return;
        }
        Storage.setValue(
            SETTINGS_KEY,
            answer as Dictionary<Application.PropertyKeyType, Application.PropertyValueType>
        );
        var colors = answer["colors"];
        if (colors instanceof Dictionary) {
            Theme.apply(colors);
        }
        WatchUi.requestUpdate();
    }

    function canRecord() as Boolean {
        return isOn(IS_WATCH_ENABLED, true) && isOn(IS_RECORDING_ENABLED, true);
    }

    function canUpload() as Boolean {
        return isOn("isUploadingEnabled", true);
    }

    function notice() as String? {
        if (isOn(IS_MAINTENANCE_ON, false)) {
            return maintenanceText();
        }
        return canRecord() ? null : WatchUi.loadResource(Rez.Strings.RecordingOff) as String;
    }

    function maintenanceText() as String {
        var texts = setting("maintenanceText");
        if (texts instanceof Dictionary) {
            var isCzech = System.getDeviceSettings().systemLanguage == System.LANGUAGE_CES;
            var text = texts[isCzech ? "cs" : "en"];
            if (text instanceof String && text.length() > 0) {
                return text;
            }
        }
        return WatchUi.loadResource(Rez.Strings.Maintenance) as String;
    }

    function isOn(name as String, isOnByDefault as Boolean) as Boolean {
        var value = setting(name);
        return value instanceof Boolean ? value : isOnByDefault;
    }

    function setting(name as String) as Object? {
        var settings = Storage.getValue(SETTINGS_KEY) as Dictionary<String, Object>?;
        return settings == null ? null : settings[name];
    }
}
