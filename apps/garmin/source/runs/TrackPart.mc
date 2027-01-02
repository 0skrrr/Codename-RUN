import Toybox.Lang;

class TrackPoint {
    var timeSeconds as Number;
    var gpsTimeSeconds as Number;
    var latitude as Number;
    var longitude as Number;
    var altitude as Number;
    var speed as Number;
    var quality as Number;
    var cadence as Number;

    function initialize(
        pointTimeSeconds as Number,
        fixTimeSeconds as Number,
        microLatitude as Number,
        microLongitude as Number,
        quarterMetersAltitude as Number,
        quarterMetersPerSecond as Number,
        gpsQuality as Number,
        stepsPerMinute as Number
    ) {
        timeSeconds = pointTimeSeconds;
        gpsTimeSeconds = fixTimeSeconds;
        latitude = microLatitude;
        longitude = microLongitude;
        altitude = quarterMetersAltitude;
        speed = quarterMetersPerSecond;
        quality = gpsQuality;
        cadence = stepsPerMinute;
    }
}

class TrackPart {
    static const UNKNOWN_TIME = 0;
    static const UNKNOWN_ALTITUDE = -32768;
    static const UNKNOWN_BYTE = 255;
    static const MAX_POINTS = 240;

    private const FORMAT_VERSION = 1;
    private const HEADER_BYTES = 18;
    private const POINT_BYTES = 10;
    private const MAX_TIME_STEP_SECONDS = 255;
    private const MAX_POSITION_STEP = 32767;

    private var bytes as ByteArray;
    private var pointCount as Number = 0;
    private var lastTimeSeconds as Number;
    private var lastLatitude as Number;
    private var lastLongitude as Number;

    function initialize(segmentIndex as Number, firstPoint as TrackPoint) {
        bytes = new [HEADER_BYTES + MAX_POINTS * POINT_BYTES]b;
        lastTimeSeconds = firstPoint.timeSeconds;
        lastLatitude = firstPoint.latitude;
        lastLongitude = firstPoint.longitude;
        writeByte(0, FORMAT_VERSION);
        writeByte(1, segmentIndex);
        writeNumber(2, lastTimeSeconds, Lang.NUMBER_FORMAT_SINT32);
        writeNumber(6, lastLatitude, Lang.NUMBER_FORMAT_SINT32);
        writeNumber(10, lastLongitude, Lang.NUMBER_FORMAT_SINT32);
        writeNumber(14, firstPoint.gpsTimeSeconds, Lang.NUMBER_FORMAT_SINT32);
        add(firstPoint);
    }

    function canAdd(point as TrackPoint) as Boolean {
        var timeStep = point.timeSeconds - lastTimeSeconds;
        return (
            pointCount < MAX_POINTS &&
            timeStep >= 0 &&
            timeStep <= MAX_TIME_STEP_SECONDS &&
            (point.latitude - lastLatitude).abs() <= MAX_POSITION_STEP &&
            (point.longitude - lastLongitude).abs() <= MAX_POSITION_STEP
        );
    }

    function add(point as TrackPoint) as Void {
        var offset = HEADER_BYTES + pointCount * POINT_BYTES;
        writeByte(offset, point.timeSeconds - lastTimeSeconds);
        writeNumber(offset + 1, point.latitude - lastLatitude, Lang.NUMBER_FORMAT_SINT16);
        writeNumber(offset + 3, point.longitude - lastLongitude, Lang.NUMBER_FORMAT_SINT16);
        writeNumber(offset + 5, point.altitude, Lang.NUMBER_FORMAT_SINT16);
        writeByte(offset + 7, point.speed);
        writeByte(offset + 8, point.quality);
        writeByte(offset + 9, point.cadence);
        pointCount += 1;
        lastTimeSeconds = point.timeSeconds;
        lastLatitude = point.latitude;
        lastLongitude = point.longitude;
    }

    function size() as Number {
        return pointCount;
    }

    function toBytes() as ByteArray {
        return bytes.slice(0, HEADER_BYTES + pointCount * POINT_BYTES);
    }

    private function writeByte(offset as Number, value as Number) as Void {
        bytes[offset] = value;
    }

    private function writeNumber(offset as Number, value as Number, format as NumberFormat) as Void {
        bytes.encodeNumber(value, format, { :offset => offset, :endianness => Lang.ENDIAN_BIG });
    }
}
