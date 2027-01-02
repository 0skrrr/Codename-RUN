import Toybox.Application;
import Toybox.Application.Storage;
import Toybox.Communications;
import Toybox.Lang;

(:background)
module Server {
    const STATUS_OK = 200;
    const STATUS_BAD_REQUEST = 400;
    const STATUS_UNAUTHORIZED = 401;
    const STATUS_NOT_FOUND = 404;
    const STATUS_CONFLICT = 409;
    const STATUS_GONE = 410;
    const STATUS_TOO_LARGE = 413;
    const STATUS_UPDATE_REQUIRED = 426;

    const CLIENT_HEADER = "x-codename-run-client";
    const CLIENT_NAME = "garmin/";
    const APP_VERSION_KEY = "appVersion";

    typedef Answer as Communications.ContentType?;
    typedef AnswerCallback as (Method(status as Number, answer as Answer) as Void);

    function appVersion() as String {
        return Storage.getValue(APP_VERSION_KEY) as String;
    }

    function rememberAppVersion(version as String) as Void {
        Storage.setValue(APP_VERSION_KEY, version);
    }

    function read(
        path as String,
        query as Dictionary<Object, Object>,
        token as String?,
        onAnswer as AnswerCallback
    ) as Void {
        send(Communications.HTTP_REQUEST_METHOD_GET, path, query, token, onAnswer);
    }

    function create(
        path as String,
        content as Dictionary<Object, Object>,
        token as String?,
        onAnswer as AnswerCallback
    ) as Void {
        send(Communications.HTTP_REQUEST_METHOD_POST, path, content, token, onAnswer);
    }

    function store(
        path as String,
        content as Dictionary<Object, Object>,
        token as String?,
        onAnswer as AnswerCallback
    ) as Void {
        send(Communications.HTTP_REQUEST_METHOD_PUT, path, content, token, onAnswer);
    }

    function send(
        httpMethod as Communications.HttpRequestMethod,
        path as String,
        parameters as Dictionary<Object, Object>,
        token as String?,
        onAnswer as AnswerCallback
    ) as Void {
        var headers =
            ({
                "Content-Type" => Communications.REQUEST_CONTENT_TYPE_JSON,
                CLIENT_HEADER => CLIENT_NAME + appVersion(),
            }) as Dictionary;
        if (token != null) {
            headers.put("Authorization", "Bearer " + token);
        }
        var options = {
            :method => httpMethod,
            :headers => headers,
            :responseType => Communications.HTTP_RESPONSE_CONTENT_TYPE_JSON,
        };
        var baseUrl = Application.Properties.getValue("ServerUrl") as String;
        Communications.makeWebRequest(baseUrl + path, parameters, options, onAnswer);
    }
}
