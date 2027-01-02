import Toybox.Application.Storage;
import Toybox.Lang;

(:background)
module Account {
    const ACCOUNT_KEY = "account";
    const TOKEN = "token";
    const PLAYER_NAME = "playerName";

    function token() as String? {
        return read(TOKEN);
    }

    function playerName() as String? {
        return read(PLAYER_NAME);
    }

    function isLinked() as Boolean {
        return token() != null;
    }

    function link(newToken as String, newPlayerName as String?) as Void {
        Storage.setValue(ACCOUNT_KEY, { TOKEN => newToken, PLAYER_NAME => newPlayerName });
    }

    function unlink() as Void {
        Storage.deleteValue(ACCOUNT_KEY);
    }

    function read(field as String) as String? {
        var account = Storage.getValue(ACCOUNT_KEY) as Dictionary<String, String?>?;
        return account == null ? null : account[field];
    }
}
