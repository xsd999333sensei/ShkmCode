package com.shkmcode.app.ui

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.util.Log
import android.view.KeyEvent
import android.view.MotionEvent
import com.termux.terminal.TerminalSession
import com.termux.terminal.TerminalSessionClient
import com.termux.view.TerminalView
import com.termux.view.TerminalViewClient

/**
 * 基于 Termux terminal-emulator / terminal-view 的真实 PTY 会话控制器（来自开源 termux-app，
 * 经 AiCode 的模块化版本引入）。负责创建 / 重启本地 sh 会话，并把终端事件桥接到 Compose UI。
 */
class LocalTerminalController(private val appContext: Context) {

    private var session: TerminalSession? = null
    private var attachedView: TerminalView? = null

    var ctrlDown = false
    var altDown = false
    var shiftDown = false

    fun currentSession(): TerminalSession? = session

    /** 创建或复用本地 sh 会话，工作目录为传入的工作区路径。 */
    fun ensureSession(cwdPath: String): TerminalSession {
        val existing = session
        if (existing != null && existing.isRunning) return existing
        existing?.finishIfRunning()
        return createSession(cwdPath)
    }

    private fun createSession(cwdPath: String): TerminalSession {
        val home = appContext.filesDir.absolutePath
        val env = arrayOf(
            "TERM=xterm-256color",
            "HOME=$home",
            "PREFIX=$home/usr",
            "PATH=/system/bin:/system/xbin:/vendor/bin:/product/bin",
            "LANG=C.UTF-8",
        )
        val client = SessionClient()
        val created = TerminalSession("/system/bin/sh", cwdPath, arrayOf("-i"), env, 2000, client)
        created.updateSize(80, 24)
        session = created
        attachedView?.attachSession(created)
        return created
    }

    fun bindView(view: TerminalView) {
        attachedView = view
    }

    fun unbindView(view: TerminalView) {
        if (attachedView === view) attachedView = null
    }

    fun restart(cwdPath: String) {
        session?.finishIfRunning()
        session = null
        val created = createSession(cwdPath)
        attachedView?.attachSession(created)
    }

    fun write(text: String) {
        val s = session ?: return
        if (!s.isRunning) return
        val bytes = text.toByteArray(Charsets.UTF_8)
        s.write(bytes, 0, bytes.size)
    }

    fun sendEscapeSequence(sequence: String) {
        write(sequence)
        ctrlDown = false
        altDown = false
    }

    fun requestKeyboard() {
        attachedView?.let { view ->
            view.requestFocus()
            val imm = appContext.getSystemService(Context.INPUT_METHOD_SERVICE) as? android.view.inputmethod.InputMethodManager
            imm?.restartInput(view)
            imm?.showSoftInput(view, android.view.inputmethod.InputMethodManager.SHOW_IMPLICIT)
        }
    }

    fun viewClient(viewProvider: () -> TerminalView?): TerminalViewClient = object : TerminalViewClient {
        override fun onScale(scale: Float) {}
        override fun onScaleBegin() {}
        override fun onScaleEnd() {}
        override fun onSingleTapUp(e: MotionEvent?) {
            requestKeyboard()
        }

        override fun shouldBackButtonBeMappedToEscape(): Boolean = false
        override fun shouldEnforceCharBasedInput(): Boolean = false
        override fun shouldUseCtrlSpaceWorkaround(): Boolean = false
        override fun isTerminalViewSelected(): Boolean = true
        override fun copyModeChanged(copyMode: Boolean) {}
        override fun onKeyDown(keyCode: Int, e: KeyEvent?, session: TerminalSession?): Boolean = false
        override fun onKeyUp(keyCode: Int, e: KeyEvent?): Boolean = false
        override fun onLongPress(event: MotionEvent?): Boolean = false
        override fun readControlKey(): Boolean = ctrlDown
        override fun readAltKey(): Boolean = altDown
        override fun readShiftKey(): Boolean = shiftDown
        override fun readFnKey(): Boolean = false

        override fun onCodePoint(codePoint: Int, ctrlDown: Boolean, session: TerminalSession?): Boolean = false

        override fun onEmulatorSet() {
            viewProvider()?.onScreenUpdated()
        }

        override fun logError(tag: String?, message: String?) { Log.e(tag ?: "Terminal", message ?: "") }
        override fun logWarn(tag: String?, message: String?) { Log.w(tag ?: "Terminal", message ?: "") }
        override fun logInfo(tag: String?, message: String?) { Log.i(tag ?: "Terminal", message ?: "") }
        override fun logDebug(tag: String?, message: String?) { Log.d(tag ?: "Terminal", message ?: "") }
        override fun logVerbose(tag: String?, message: String?) { Log.v(tag ?: "Terminal", message ?: "") }
        override fun logStackTraceWithMessage(tag: String?, message: String?, e: Exception?) {
            Log.e(tag ?: "Terminal", message ?: "", e)
        }
        override fun logStackTrace(tag: String?, e: Exception?) { Log.e(tag ?: "Terminal", "", e) }
    }

    private inner class SessionClient : TerminalSessionClient {
        override fun onTextChanged(changedSession: TerminalSession) {
            attachedView?.onScreenUpdated()
        }

        override fun onTitleChanged(changedSession: TerminalSession) {}
        override fun onSessionFinished(finishedSession: TerminalSession) {
            attachedView?.onScreenUpdated()
        }

        override fun onCopyTextToClipboard(session: TerminalSession, text: String?) {
            if (text.isNullOrEmpty()) return
            val cm = appContext.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
            cm?.setPrimaryClip(ClipData.newPlainText("terminal", text))
        }

        override fun onPasteTextFromClipboard(session: TerminalSession?) {
            val cm = appContext.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
            val text = cm?.primaryClip?.getItemAt(0)?.coerceToText(appContext)?.toString() ?: return
            if (text.isNotEmpty()) {
                val bytes = text.toByteArray(Charsets.UTF_8)
                session?.write(bytes, 0, bytes.size)
            }
        }

        override fun onBell(session: TerminalSession) {}
        override fun onColorsChanged(session: TerminalSession) {
            attachedView?.onScreenUpdated()
        }

        override fun onTerminalCursorStateChange(state: Boolean) {}
        override fun getTerminalCursorStyle(): Int? = 0

        override fun logError(tag: String?, message: String?) { Log.e(tag ?: "Terminal", message ?: "") }
        override fun logWarn(tag: String?, message: String?) { Log.w(tag ?: "Terminal", message ?: "") }
        override fun logInfo(tag: String?, message: String?) { Log.i(tag ?: "Terminal", message ?: "") }
        override fun logDebug(tag: String?, message: String?) { Log.d(tag ?: "Terminal", message ?: "") }
        override fun logVerbose(tag: String?, message: String?) { Log.v(tag ?: "Terminal", message ?: "") }
        override fun logStackTraceWithMessage(tag: String?, message: String?, e: Exception?) {
            Log.e(tag ?: "Terminal", message ?: "", e)
        }
        override fun logStackTrace(tag: String?, e: Exception?) { Log.e(tag ?: "Terminal", "", e) }
    }
}
