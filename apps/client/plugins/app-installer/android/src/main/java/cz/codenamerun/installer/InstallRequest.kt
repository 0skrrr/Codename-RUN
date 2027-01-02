package cz.codenamerun.installer

import app.tauri.annotation.InvokeArg

@InvokeArg
class InstallRequest {
    lateinit var fileName: String
}
