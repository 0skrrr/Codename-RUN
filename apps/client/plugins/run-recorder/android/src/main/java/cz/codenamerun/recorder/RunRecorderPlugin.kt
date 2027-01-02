package cz.codenamerun.recorder

import android.Manifest
import android.app.Activity
import android.app.ActivityManager
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.location.LocationManager
import android.net.Uri
import android.provider.Settings
import androidx.core.content.ContextCompat
import androidx.core.location.LocationManagerCompat
import app.tauri.annotation.Command
import app.tauri.annotation.Permission
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@TauriPlugin(
    permissions = [
        Permission(
            strings = [
                Manifest.permission.ACCESS_FINE_LOCATION,
                Manifest.permission.ACCESS_COARSE_LOCATION,
            ],
            alias = "location",
        ),
        Permission(strings = [Manifest.permission.POST_NOTIFICATIONS], alias = "notifications"),
        Permission(strings = [Manifest.permission.ACTIVITY_RECOGNITION], alias = "steps"),
    ],
)
class RunRecorderPlugin(private val activity: Activity) : Plugin(activity) {
    @Command
    fun runsDirectory(invoke: Invoke) {
        val directory = File(activity.noBackupFilesDir, RUNS_DIRECTORY)
        invoke.resolve(JSObject().put("path", directory.path))
    }

    @Command
    fun status(invoke: Invoke) {
        val status = JSObject()
            .put("isRunning", isRecorderRunning())
            .put("isLocationOn", isLocationOn())
        invoke.resolve(status)
    }

    @Command
    fun record(invoke: Invoke) {
        val session = invoke.parseArgs(RecordingSession::class.java)
        val intent = RunRecorderService.intent(activity, RunRecorderService.ACTION_RECORD)
        ContextCompat.startForegroundService(activity, session.putInto(intent))
        invoke.resolve()
    }

    @Command
    fun pause(invoke: Invoke) = send(invoke, RunRecorderService.ACTION_PAUSE)

    @Command
    fun finish(invoke: Invoke) = send(invoke, RunRecorderService.ACTION_FINISH)

    @Command
    fun openBatterySettings(invoke: Invoke) {
        val neverSleepingApps = Intent(SAMSUNG_APP_LIST_ACTION)
            .setPackage(SAMSUNG_DEVICE_CARE)
            .putExtra(SAMSUNG_LIST_TYPE, SAMSUNG_NEVER_SLEEPING)
        val appDetails = Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS)
            .setData(Uri.fromParts("package", activity.packageName, null))
        if (!open(neverSleepingApps)) open(appDetails)
        invoke.resolve()
    }

    private fun send(invoke: Invoke, action: String) {
        activity.startService(RunRecorderService.intent(activity, action))
        invoke.resolve()
    }

    private fun open(intent: Intent): Boolean = try {
        activity.startActivity(intent)
        true
    } catch (_: ActivityNotFoundException) {
        false
    } catch (_: SecurityException) {
        false
    }

    private fun isLocationOn(): Boolean {
        val manager = activity.getSystemService(Context.LOCATION_SERVICE) as LocationManager
        return LocationManagerCompat.isLocationEnabled(manager)
    }

    @Suppress("DEPRECATION")
    private fun isRecorderRunning(): Boolean {
        val manager = activity.getSystemService(Context.ACTIVITY_SERVICE) as ActivityManager
        return manager.getRunningServices(Int.MAX_VALUE).any {
            it.service.className == RunRecorderService::class.java.name && it.pid != 0
        }
    }

    companion object {
        private const val RUNS_DIRECTORY = "runs"
        private const val SAMSUNG_DEVICE_CARE = "com.samsung.android.lool"
        private const val SAMSUNG_APP_LIST_ACTION =
            "com.samsung.android.sm.ACTION_OPEN_CHECKABLE_LISTACTIVITY"
        private const val SAMSUNG_LIST_TYPE = "activity_type"
        private const val SAMSUNG_NEVER_SLEEPING = 2
    }
}
