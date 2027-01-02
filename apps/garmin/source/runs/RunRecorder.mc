import Toybox.Activity;
import Toybox.ActivityRecording;
import Toybox.Application;
import Toybox.Lang;
import Toybox.Math;
import Toybox.Position;
import Toybox.Time;
import Toybox.WatchUi;

class RunRecorder {
    enum State {
        STATE_READY,
        STATE_RUNNING,
        STATE_PAUSED,
    }

    private const POINTS_BETWEEN_SAVES = 30;
    private const MICRODEGREES = 1000000;
    private const QUARTERS = 4;
    private const MAX_ALTITUDE = 32767;
    private const MAX_BYTE_VALUE = 254;
    private const MAX_SEGMENTS = 250;

    private const DETAILED_TRACK_BYTES = 60000;
    private const REDUCED_TRACK_BYTES = 90000;
    private const FULL_TRACK_BYTES = 115000;
    private const DETAILED_INTERVAL_SECONDS = 1;
    private const REDUCED_INTERVAL_SECONDS = 3;
    private const SPARSE_INTERVAL_SECONDS = 10;

    private var state as State = STATE_READY;
    private var gpsQuality as Position.Quality = Position.QUALITY_NOT_AVAILABLE;
    private var session as ActivityRecording.Session?;
    private var run as StoredRun = ({}) as StoredRun;
    private var segments as Array<Array<Number> > = [] as Array<Array<Number> >;
    private var clock as RunClock = new RunClock();
    private var part as TrackPart?;
    private var lastPointAt as Number = 0;
    private var bytesInOtherRuns as Number = 0;
    private var bytesInFullParts as Number = 0;
    private var savedPartCount as Number = 0;
    private var isStorageFull as Boolean = false;

    function getState() as State {
        return state;
    }

    function hasGoodGps() as Boolean {
        return gpsQuality >= Position.QUALITY_USABLE;
    }

    function isTrackCutShort() as Boolean {
        return isStorageFull;
    }

    function startGps() as Void {
        Position.enableLocationEvents(Position.LOCATION_CONTINUOUS, method(:onPosition));
    }

    function stopGps() as Void {
        Position.enableLocationEvents(Position.LOCATION_DISABLE, method(:onPosition));
    }

    function start(choice as RunChoice) as Void {
        clock = new RunClock();
        var now = clock.nowSeconds();
        segments = [[now, now]] as Array<Array<Number> >;
        part = null;
        lastPointAt = 0;
        bytesInOtherRuns = RunStore.storedBytes();
        bytesInFullParts = 0;
        savedPartCount = 0;
        isStorageFull = false;
        run =
            ({
                RunStore.RUN_ID => RunId.random(),
                RunStore.STARTED_AT => now,
                RunStore.FINISHED_AT => now,
                RunStore.ACTIVITY => choice.activity(),
                RunStore.RUN_KIND => choice.kind(),
                RunStore.APP_VERSION => Server.appVersion(),
                RunStore.PART_COUNT => 0,
                RunStore.SENT_PARTS => 0,
                RunStore.STORED_BYTES => 0,
                RunStore.IS_REFUSED => false,
            }) as StoredRun;
        var newSession = ActivityRecording.createSession({
            :name => WatchUi.loadResource(Rez.Strings.AppName) as String,
            :sport => choice.sport(),
        });
        newSession.start();
        session = newSession;
        state = STATE_RUNNING;
        save();
    }

    function pause() as Void {
        if (state != STATE_RUNNING) {
            return;
        }
        var runningSession = session;
        if (runningSession != null) {
            runningSession.stop();
        }
        closeSegment();
        state = STATE_PAUSED;
        save();
    }

    function resume() as Void {
        if (state != STATE_PAUSED) {
            return;
        }
        var pausedSession = session;
        if (pausedSession != null) {
            pausedSession.start();
        }
        if (segments.size() < MAX_SEGMENTS) {
            var now = clock.nowSeconds();
            segments.add([now, now]);
            closePart();
        }
        state = STATE_RUNNING;
        save();
    }

    function finish() as Void {
        pause();
        var finishedSession = session;
        if (finishedSession != null) {
            finishedSession.save();
        }
        session = null;
        state = STATE_READY;
        RunStore.moveActiveRunToWaiting();
    }

    function discard() as Void {
        var unwantedSession = session;
        if (unwantedSession != null) {
            unwantedSession.stop();
            unwantedSession.discard();
        }
        session = null;
        part = null;
        state = STATE_READY;
        RunStore.discardActiveRun();
    }

    function onPosition(info as Position.Info) as Void {
        gpsQuality = info.accuracy;
        if (state == STATE_RUNNING && gpsQuality >= Position.QUALITY_POOR && info.position != null) {
            record(info, info.position as Position.Location);
        }
        WatchUi.requestUpdate();
    }

    private function record(info as Position.Info, position as Position.Location) as Void {
        var now = clock.nowSeconds();
        if (isStorageFull || now - lastPointAt < pointIntervalSeconds()) {
            return;
        }
        lastPointAt = now;
        addPoint(toTrackPoint(now, info, position));
        closeSegment();
        if ((part as TrackPart).size() % POINTS_BETWEEN_SAVES == 0) {
            save();
        }
    }

    private function addPoint(point as TrackPoint) as Void {
        var currentPart = part;
        if (currentPart != null && currentPart.canAdd(point)) {
            currentPart.add(point);
            return;
        }
        closePart();
        part = new TrackPart(segments.size() - 1, point);
        run.put(RunStore.PART_COUNT, (run[RunStore.PART_COUNT] as Number) + 1);
    }

    private function closePart() as Void {
        if (part == null) {
            return;
        }
        save();
        bytesInFullParts = run[RunStore.STORED_BYTES] as Number;
        part = null;
    }

    private function closeSegment() as Void {
        var now = clock.nowSeconds();
        segments[segments.size() - 1][1] = now;
        run.put(RunStore.FINISHED_AT, now);
    }

    private function save() as Void {
        run.put(RunStore.SEGMENTS, segments as Array<Application.PropertyValueType>);
        try {
            savePart();
            RunStore.saveActiveRun(run);
        } catch (exception instanceof Lang.StorageFullException) {
            isStorageFull = true;
            part = null;
            run.put(RunStore.PART_COUNT, savedPartCount);
        }
    }

    private function savePart() as Void {
        var currentPart = part;
        if (currentPart == null) {
            return;
        }
        var partCount = run[RunStore.PART_COUNT] as Number;
        var track = currentPart.toBytes();
        RunStore.savePart(run, partCount - 1, track);
        run.put(RunStore.STORED_BYTES, bytesInFullParts + track.size());
        savedPartCount = partCount;
    }

    private function pointIntervalSeconds() as Number {
        var bytes = bytesInOtherRuns + (run[RunStore.STORED_BYTES] as Number);
        if (bytes < DETAILED_TRACK_BYTES) {
            return DETAILED_INTERVAL_SECONDS;
        }
        if (bytes < REDUCED_TRACK_BYTES) {
            return REDUCED_INTERVAL_SECONDS;
        }
        if (bytes >= FULL_TRACK_BYTES) {
            isStorageFull = true;
        }
        return SPARSE_INTERVAL_SECONDS;
    }

    private function toTrackPoint(now as Number, info as Position.Info, position as Position.Location) as TrackPoint {
        var degrees = position.toDegrees();
        var activity = Activity.getActivityInfo();
        return new TrackPoint(
            now,
            gpsTimeSeconds(info.when),
            Math.round(degrees[0] * MICRODEGREES).toNumber(),
            Math.round(degrees[1] * MICRODEGREES).toNumber(),
            altitudeQuarters(info.altitude),
            byteValue(info.speed, QUARTERS),
            info.accuracy as Number,
            byteValue(activity == null ? null : activity.currentCadence, 1)
        );
    }

    private function gpsTimeSeconds(fixTime as Time.Moment?) as Number {
        return fixTime == null ? TrackPart.UNKNOWN_TIME : fixTime.value();
    }

    private function altitudeQuarters(altitude as Float?) as Number {
        if (altitude == null) {
            return TrackPart.UNKNOWN_ALTITUDE;
        }
        var quarters = Math.round(altitude * QUARTERS).toNumber();
        return quarters.abs() > MAX_ALTITUDE ? TrackPart.UNKNOWN_ALTITUDE : quarters;
    }

    private function byteValue(value as Numeric?, scale as Number) as Number {
        if (value == null || value < 0) {
            return TrackPart.UNKNOWN_BYTE;
        }
        var scaled = Math.round(value * scale).toNumber();
        return scaled > MAX_BYTE_VALUE ? MAX_BYTE_VALUE : scaled;
    }
}
