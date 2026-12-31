package cz.codenamerun.recorder

import android.app.Notification
import android.app.PendingIntent
import android.content.Context
import androidx.core.app.NotificationChannelCompat
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat

class RecordingNotification(private val context: Context, private val texts: NotificationTexts) {
    init {
        val channel = NotificationChannelCompat
            .Builder(CHANNEL_ID, NotificationManagerCompat.IMPORTANCE_LOW)
            .setName(texts.channelName)
            .build()
        NotificationManagerCompat.from(context).createNotificationChannel(channel)
    }

    fun build(isPaused: Boolean): Notification = NotificationCompat.Builder(context, CHANNEL_ID)
        .setSmallIcon(R.drawable.ic_run_recorder)
        .setContentTitle(if (isPaused) texts.paused else texts.recording)
        .setCategory(NotificationCompat.CATEGORY_WORKOUT)
        .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
        .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
        .setOngoing(true)
        .setContentIntent(openApp())
        .addAction(if (isPaused) resumeAction() else pauseAction())
        .build()

    private fun pauseAction() = action(texts.pauseAction, RunRecorderService.ACTION_PAUSE)

    private fun resumeAction() = action(texts.resumeAction, RunRecorderService.ACTION_RECORD)

    private fun action(text: String, serviceAction: String): NotificationCompat.Action {
        val intent = RunRecorderService.intent(context, serviceAction)
        val pending = PendingIntent.getService(context, 0, intent, PendingIntent.FLAG_IMMUTABLE)
        return NotificationCompat.Action.Builder(0, text, pending).build()
    }

    private fun openApp(): PendingIntent? =
        context.packageManager.getLaunchIntentForPackage(context.packageName)?.let {
            PendingIntent.getActivity(context, 0, it, PendingIntent.FLAG_IMMUTABLE)
        }

    companion object {
        const val NOTIFICATION_ID = 1
        private const val CHANNEL_ID = "run-recording"
    }
}
