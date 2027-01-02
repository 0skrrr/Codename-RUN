import Toybox.Application;
import Toybox.Application.Storage;
import Toybox.Lang;

(:background)
module RunResults {
    const LATEST_RUN_KEY = "latestSentRun";
    const LATEST_RESULT_KEY = "latestResult";

    function expect(run as StoredRun) as Void {
        Storage.setValue(LATEST_RUN_KEY, run[RunStore.RUN_ID] as String);
        Storage.deleteValue(LATEST_RESULT_KEY);
    }

    function latestRunId() as String? {
        return Storage.getValue(LATEST_RUN_KEY) as String?;
    }

    function latest() as Dictionary<String, Application.PropertyValueType>? {
        return Storage.getValue(LATEST_RESULT_KEY) as Dictionary<String, Application.PropertyValueType>?;
    }

    function save(result as Dictionary) as Void {
        Storage.setValue(
            LATEST_RESULT_KEY,
            result as Dictionary<Application.PropertyKeyType, Application.PropertyValueType>
        );
    }

    function forget() as Void {
        Storage.deleteValue(LATEST_RUN_KEY);
        Storage.deleteValue(LATEST_RESULT_KEY);
    }
}
