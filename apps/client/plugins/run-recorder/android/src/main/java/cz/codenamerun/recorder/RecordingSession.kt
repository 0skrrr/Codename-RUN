package cz.codenamerun.recorder

import android.content.Context
import android.content.Intent
import androidx.core.content.edit
import app.tauri.annotation.InvokeArg
import java.io.File

@InvokeArg
class NotificationTexts {
    var channelName: String = ""
    var recording: String = ""
    var paused: String = ""
    var pauseAction: String = ""
    var resumeAction: String = ""
}

@InvokeArg
class RecordingSession {
    var journalPath: String = ""
    var appVersion: String = ""
    var formatVersion: Int = 0
    var activity: String = ""
    var kind: String = ""
    var texts: NotificationTexts = NotificationTexts()

    val journalFile: File
        get() = File(journalPath)

    fun putInto(intent: Intent): Intent {
        toMap().forEach { (key, value) -> intent.putExtra(key, value) }
        return intent.putExtra(FORMAT_VERSION, formatVersion)
    }

    fun save(context: Context) {
        preferences(context).edit(commit = true) {
            toMap().forEach { (key, value) -> putString(key, value) }
            putInt(FORMAT_VERSION, formatVersion)
        }
    }

    private fun toMap(): Map<String, String> = mapOf(
        JOURNAL_PATH to journalPath,
        APP_VERSION to appVersion,
        ACTIVITY to activity,
        KIND to kind,
        CHANNEL_NAME to texts.channelName,
        RECORDING_TEXT to texts.recording,
        PAUSED_TEXT to texts.paused,
        PAUSE_ACTION_TEXT to texts.pauseAction,
        RESUME_ACTION_TEXT to texts.resumeAction,
    )

    companion object {
        private const val PREFERENCES = "run-recorder"
        private const val JOURNAL_PATH = "journalPath"
        private const val APP_VERSION = "appVersion"
        private const val ACTIVITY = "activity"
        private const val KIND = "kind"
        private const val FORMAT_VERSION = "formatVersion"
        private const val CHANNEL_NAME = "channelName"
        private const val RECORDING_TEXT = "recordingText"
        private const val PAUSED_TEXT = "pausedText"
        private const val PAUSE_ACTION_TEXT = "pauseActionText"
        private const val RESUME_ACTION_TEXT = "resumeActionText"

        fun from(intent: Intent): RecordingSession? =
            from(intent::getStringExtra, intent.getIntExtra(FORMAT_VERSION, 0))

        fun saved(context: Context): RecordingSession? {
            val preferences = preferences(context)
            return from({ preferences.getString(it, null) }, preferences.getInt(FORMAT_VERSION, 0))
        }

        private fun from(read: (String) -> String?, savedFormatVersion: Int): RecordingSession? {
            val path = read(JOURNAL_PATH) ?: return null
            return RecordingSession().apply {
                journalPath = path
                appVersion = read(APP_VERSION).orEmpty()
                formatVersion = savedFormatVersion
                activity = read(ACTIVITY).orEmpty()
                kind = read(KIND).orEmpty()
                texts.channelName = read(CHANNEL_NAME).orEmpty()
                texts.recording = read(RECORDING_TEXT).orEmpty()
                texts.paused = read(PAUSED_TEXT).orEmpty()
                texts.pauseAction = read(PAUSE_ACTION_TEXT).orEmpty()
                texts.resumeAction = read(RESUME_ACTION_TEXT).orEmpty()
            }
        }

        private fun preferences(context: Context) =
            context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
    }
}
