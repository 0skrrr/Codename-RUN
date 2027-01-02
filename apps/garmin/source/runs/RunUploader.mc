import Toybox.Lang;
import Toybox.StringUtil;

(:background)
class RunUploader {
    private const WATCH_RUNS_PATH = "/v1/watch/runs/";
    private const MAX_RESTARTS = 1;

    private var onDone as (Method() as Void);
    private var run as StoredRun = ({}) as StoredRun;
    private var isSending as Boolean = false;
    private var restarts as Number = 0;

    function initialize(doneCallback as (Method() as Void)) {
        onDone = doneCallback;
    }

    function isBusy() as Boolean {
        return isSending;
    }

    function start() as Void {
        if (isSending) {
            return;
        }
        restarts = 0;
        isSending = true;
        sendNextRun();
    }

    function onPartAnswer(status as Number, answer as Server.Answer) as Void {
        if (status == Server.STATUS_OK) {
            run.put(RunStore.SENT_PARTS, sentParts() + 1);
            RunStore.saveWaitingRun(run);
            sendNextStep();
        } else {
            handleProblem(status);
        }
    }

    function onRunAnswer(status as Number, answer as Server.Answer) as Void {
        if (status == Server.STATUS_OK) {
            RunResults.expect(run);
            RunStore.deleteWaitingRun(run);
            sendNextRun();
        } else if (status == Server.STATUS_CONFLICT && restarts < MAX_RESTARTS) {
            restarts += 1;
            run.put(RunStore.SENT_PARTS, 0);
            RunStore.saveWaitingRun(run);
            sendNextStep();
        } else {
            handleProblem(status);
        }
    }

    private function sendNextRun() as Void {
        var nextRun = RunStore.nextRunToSend();
        if (nextRun == null || !Account.isLinked() || !LiveSettings.canUpload()) {
            finish();
            return;
        }
        run = nextRun;
        sendNextStep();
    }

    private function sendNextStep() as Void {
        if (sentParts() < (run[RunStore.PART_COUNT] as Number)) {
            sendPart(sentParts());
        } else {
            sendRun();
        }
    }

    private function sendPart(partIndex as Number) as Void {
        var track = RunStore.readPart(run, partIndex);
        if (track == null) {
            refuse();
            return;
        }
        var encodedTrack =
            StringUtil.convertEncodedString(track, {
                :fromRepresentation => StringUtil.REPRESENTATION_BYTE_ARRAY,
                :toRepresentation => StringUtil.REPRESENTATION_STRING_BASE64,
            }) as String;
        Server.store(
            runPath() + "/parts/" + partIndex,
            { "track" => encodedTrack },
            Account.token(),
            method(:onPartAnswer)
        );
    }

    private function sendRun() as Void {
        var content =
            ({
                RunStore.APP_VERSION => run[RunStore.APP_VERSION],
                RunStore.STARTED_AT => run[RunStore.STARTED_AT],
                RunStore.FINISHED_AT => run[RunStore.FINISHED_AT],
                RunStore.ACTIVITY => run[RunStore.ACTIVITY],
                RunStore.RUN_KIND => run[RunStore.RUN_KIND],
                RunStore.SEGMENTS => run[RunStore.SEGMENTS],
                RunStore.PART_COUNT => run[RunStore.PART_COUNT],
            }) as Dictionary<Object, Object>;
        Server.store(runPath(), content, Account.token(), method(:onRunAnswer));
    }

    private function handleProblem(status as Number) as Void {
        switch (status) {
            case Server.STATUS_UNAUTHORIZED:
                Account.unlink();
                finish();
                break;
            case Server.STATUS_GONE:
                RunStore.deleteWaitingRun(run);
                sendNextRun();
                break;
            case Server.STATUS_BAD_REQUEST:
            case Server.STATUS_CONFLICT:
            case Server.STATUS_TOO_LARGE:
                refuse();
                break;
            default:
                finish();
                break;
        }
    }

    private function refuse() as Void {
        run.put(RunStore.IS_REFUSED, true);
        RunStore.saveWaitingRun(run);
        sendNextRun();
    }

    private function finish() as Void {
        isSending = false;
        onDone.invoke();
    }

    private function sentParts() as Number {
        return run[RunStore.SENT_PARTS] as Number;
    }

    private function runPath() as String {
        return WATCH_RUNS_PATH + (run[RunStore.RUN_ID] as String);
    }
}
