package cz.codenamerun.recorder

import android.Manifest
import android.annotation.SuppressLint
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ServiceInfo
import android.location.Location
import android.location.LocationManager
import android.os.Build
import android.os.IBinder
import android.os.PowerManager
import android.util.Log
import androidx.core.app.ServiceCompat
import androidx.core.location.LocationListenerCompat
import androidx.core.location.LocationManagerCompat
import androidx.core.location.LocationRequestCompat
import java.io.IOException
import java.util.concurrent.Executors

class RunRecorderService : Service(), LocationListenerCompat {
    private val worker = Executors.newSingleThreadExecutor()
    private val locationManager by lazy { getSystemService(LOCATION_SERVICE) as LocationManager }
    private val wakeLock by lazy {
        (getSystemService(POWER_SERVICE) as PowerManager)
            .newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, WAKE_LOCK_TAG)
            .apply { setReferenceCounted(false) }
    }
    private val stepCounter by lazy { StepCounter(this) }
    private var session: RecordingSession? = null
    private var journal: RunJournal? = null
    private var isTracking = false

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val current = intent?.let(RecordingSession::from) ?: session ?: RecordingSession.saved(this)
        if (current == null) {
            stopSelf()
            return START_NOT_STICKY
        }
        session = current
        val action = intent?.action ?: actionAfterRestart(current)
        if (action == null || !showNotification(current, isPaused = action != ACTION_RECORD)) {
            stopSelf()
            return START_NOT_STICKY
        }
        worker.execute { stopOnStorageFailure { handle(action, current) } }
        return START_STICKY
    }

    override fun onLocationChanged(location: Location) = onLocationChanged(listOf(location))

    override fun onLocationChanged(locations: List<Location>) = stopOnStorageFailure {
        if (isTracking) journal?.points(locations)
    }

    override fun onDestroy() {
        locationManager.removeUpdates(this)
        stepCounter.stop()
        wakeLock.release()
        worker.execute { journal?.close() }
        worker.shutdown()
        super.onDestroy()
    }

    private fun actionAfterRestart(session: RecordingSession): String? =
        when (RunJournal.endOf(session.journalFile)) {
            JournalEnd.RECORDING -> ACTION_RECORD
            JournalEnd.PAUSED -> ACTION_PAUSE
            JournalEnd.MISSING, JournalEnd.FINISHED -> null
        }

    private fun handle(action: String, session: RecordingSession) {
        when (action) {
            ACTION_RECORD -> record(session)
            ACTION_PAUSE -> pause()
            ACTION_FINISH -> finish()
        }
    }

    private fun record(session: RecordingSession) {
        if (isTracking) return
        val isNew = RunJournal.endOf(session.journalFile) == JournalEnd.MISSING
        val openJournal = journal ?: RunJournal(session, stepCounter::stepsPerMinute).also { journal = it }
        session.save(this)
        if (isNew) openJournal.started() else openJournal.resumed()
        startTracking()
    }

    private fun pause() {
        if (!isTracking) return
        stopTracking()
        journal?.paused()
    }

    private fun finish() {
        stopTracking()
        journal?.finished()
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    @SuppressLint("MissingPermission", "WakelockTimeout")
    private fun startTracking() {
        isTracking = true
        wakeLock.acquire()
        if (canCountSteps()) stepCounter.start()
        val request = LocationRequestCompat.Builder(LOCATION_INTERVAL_MS)
            .setMinUpdateIntervalMillis(LOCATION_INTERVAL_MS)
            .setQuality(LocationRequestCompat.QUALITY_HIGH_ACCURACY)
            .build()
        LocationManagerCompat.requestLocationUpdates(
            locationManager,
            LocationManager.GPS_PROVIDER,
            request,
            worker,
            this,
        )
    }

    private fun canCountSteps(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.Q ||
            checkSelfPermission(Manifest.permission.ACTIVITY_RECOGNITION) ==
            PackageManager.PERMISSION_GRANTED

    private fun stopTracking() {
        isTracking = false
        LocationManagerCompat.removeUpdates(locationManager, this)
        stepCounter.stop()
        wakeLock.release()
    }

    private fun showNotification(session: RecordingSession, isPaused: Boolean): Boolean = try {
        ServiceCompat.startForeground(
            this,
            RecordingNotification.NOTIFICATION_ID,
            RecordingNotification(this, session.texts).build(isPaused),
            ServiceInfo.FOREGROUND_SERVICE_TYPE_LOCATION,
        )
        true
    } catch (error: SecurityException) {
        Log.w(LOG_TAG, "Location is not allowed right now", error)
        false
    } catch (error: IllegalStateException) {
        Log.w(LOG_TAG, "Recording can't start in the background", error)
        false
    }

    private fun stopOnStorageFailure(write: () -> Unit) = try {
        write()
    } catch (error: IOException) {
        Log.e(LOG_TAG, "The run can't be saved", error)
        stopTracking()
        stopSelf()
    }

    companion object {
        const val ACTION_RECORD = "cz.codenamerun.recorder.RECORD"
        const val ACTION_PAUSE = "cz.codenamerun.recorder.PAUSE"
        const val ACTION_FINISH = "cz.codenamerun.recorder.FINISH"
        private const val LOG_TAG = "RunRecorder"
        private const val WAKE_LOCK_TAG = "codename-run:recording"
        private const val LOCATION_INTERVAL_MS = 1000L

        fun intent(context: Context, action: String): Intent =
            Intent(context, RunRecorderService::class.java).setAction(action)
    }
}
