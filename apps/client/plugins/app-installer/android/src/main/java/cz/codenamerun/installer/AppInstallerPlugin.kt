package cz.codenamerun.installer

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import androidx.core.content.FileProvider
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File

@TauriPlugin
class AppInstallerPlugin(private val activity: Activity) : Plugin(activity) {
    private val updates: File
        get() = File(activity.cacheDir, UPDATES_DIRECTORY)

    @Command
    fun downloadDirectory(invoke: Invoke) {
        updates.mkdirs()
        invoke.resolve(JSObject().put("path", updates.path))
    }

    @Command
    fun install(invoke: Invoke) {
        val request = invoke.parseArgs(InstallRequest::class.java)
        val apk = File(updates, File(request.fileName).name)
        if (!isThisApp(apk)) {
            apk.delete()
            invoke.reject("The downloaded file is not this app")
            return
        }
        val uri = FileProvider.getUriForFile(activity, "${activity.packageName}.updates", apk)
        val intent = Intent(Intent.ACTION_VIEW)
            .setDataAndType(uri, APK_TYPE)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        try {
            activity.startActivity(intent)
            invoke.resolve()
        } catch (_: ActivityNotFoundException) {
            invoke.reject("This phone cannot install apps")
        }
    }

    private fun isThisApp(apk: File): Boolean {
        val archive = activity.packageManager.getPackageArchiveInfo(apk.path, 0)
        return archive?.packageName == activity.packageName
    }

    companion object {
        private const val UPDATES_DIRECTORY = "updates"
        private const val APK_TYPE = "application/vnd.android.package-archive"
    }
}
