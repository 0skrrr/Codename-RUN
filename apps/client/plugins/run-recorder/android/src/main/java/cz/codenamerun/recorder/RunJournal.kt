package cz.codenamerun.recorder

import android.location.Location
import android.os.SystemClock
import androidx.core.location.LocationCompat
import org.json.JSONObject
import java.io.Closeable
import java.io.File
import java.io.FileOutputStream
import java.io.RandomAccessFile

enum class JournalEnd { MISSING, RECORDING, PAUSED, FINISHED }

class RunJournal(
    private val session: RecordingSession,
    private val stepsPerMinute: () -> Double?,
) : Closeable {
    private val clock = RunClock(session.journalFile.lastModified())
    private val output = FileOutputStream(session.journalFile, true)
    private var syncedAtMs = 0L

    init {
        if (session.journalFile.length() > 0) output.write(LINE_END)
    }

    fun started() = event(
        entry("started")
            .put("formatVersion", session.formatVersion)
            .put("platform", "android")
            .put("appVersion", session.appVersion)
            .put("activity", session.activity)
            .put("kind", session.kind),
    )

    fun paused() = event(entry("paused"))

    fun resumed() = event(entry("resumed"))

    fun finished() = event(entry("finished"))

    fun points(locations: List<Location>) {
        output.write(locations.joinToString("") { "${toEntry(it)}\n" }.toByteArray())
        if (clock.nowMs() - syncedAtMs >= SYNC_INTERVAL_MS) sync()
    }

    override fun close() = output.close()

    private fun entry(type: String) = JSONObject().put("type", type).put("atMs", clock.nowMs())

    private fun event(entry: JSONObject) {
        output.write("$entry\n".toByteArray())
        sync()
    }

    private fun sync() {
        output.fd.sync()
        syncedAtMs = clock.nowMs()
    }

    private fun toEntry(location: Location) = JSONObject().apply {
        put("type", "point")
        put("recordedAtMs", clock.atMs(location))
        put("gpsTimeMs", location.time)
        put("latitude", location.latitude)
        put("longitude", location.longitude)
        if (location.hasAccuracy()) putMeasured("accuracyMeters", location.accuracy)
        if (location.hasAltitude()) put("altitudeMeters", location.altitude)
        if (LocationCompat.hasVerticalAccuracy(location)) {
            putMeasured("altitudeAccuracyMeters", LocationCompat.getVerticalAccuracyMeters(location))
        }
        if (location.hasSpeed()) putMeasured("speedMetersPerSecond", location.speed)
        if (location.hasBearing()) putMeasured("bearingDegrees", location.bearing)
        stepsPerMinute()?.let { put("stepsPerMinute", it) }
        put("isMock", LocationCompat.isMock(location))
    }

    private fun JSONObject.putMeasured(key: String, value: Float) = put(key, value.toDouble())

    companion object {
        private const val LINE_END = '\n'.code
        private const val SYNC_INTERVAL_MS = 10_000L
        private const val TAIL_BYTES = 1024L

        fun endOf(file: File): JournalEnd {
            if (!file.exists()) return JournalEnd.MISSING
            val lastLine = tail(file).lines().lastOrNull { it.isNotBlank() }.orEmpty()
            return when {
                lastLine.contains("\"type\":\"finished\"") -> JournalEnd.FINISHED
                lastLine.contains("\"type\":\"paused\"") -> JournalEnd.PAUSED
                else -> JournalEnd.RECORDING
            }
        }

        private fun tail(file: File): String = RandomAccessFile(file, "r").use {
            it.seek(maxOf(0L, it.length() - TAIL_BYTES))
            val bytes = ByteArray((it.length() - it.filePointer).toInt())
            it.readFully(bytes)
            String(bytes)
        }
    }
}

private class RunClock(notBeforeMs: Long) {
    private val startMs = maxOf(System.currentTimeMillis(), notBeforeMs)
    private val startElapsedMs = SystemClock.elapsedRealtime()

    fun nowMs(): Long = startMs + SystemClock.elapsedRealtime() - startElapsedMs

    fun atMs(location: Location): Long =
        startMs + LocationCompat.getElapsedRealtimeMillis(location) - startElapsedMs
}
