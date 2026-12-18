package com.shkmcode.app.data

import android.content.Context
import com.shkmcode.app.core.AppSettings
import com.shkmcode.app.core.Conversation
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json
import java.io.File

/** 轻量 JSON 文件持久化：settings.json 与 conversations.json 存放在应用私有目录。 */
class AppRepository(context: Context) {

    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
        prettyPrint = true
    }

    private val rootDir: File = context.filesDir
    private val settingsFile = File(rootDir, "settings.json")
    private val conversationsFile = File(rootDir, "conversations.json")

    /** 默认工作区：应用私有目录下的 workspace，后续可切换到外部存储目录。 */
    val defaultWorkspace: File = File(rootDir, "workspace").apply { mkdirs() }

    fun loadSettings(): AppSettings {
        if (!settingsFile.exists()) return AppSettings(workspacePath = defaultWorkspace.absolutePath)
        return runCatching {
            val loaded = json.decodeFromString<AppSettings>(settingsFile.readText())
            if (loaded.workspacePath.isBlank()) loaded.copy(workspacePath = defaultWorkspace.absolutePath) else loaded
        }.getOrElse { AppSettings(workspacePath = defaultWorkspace.absolutePath) }
    }

    fun saveSettings(settings: AppSettings) {
        runCatching { settingsFile.writeText(json.encodeToString(settings)) }
    }

    fun loadConversations(): List<Conversation> {
        if (!conversationsFile.exists()) return emptyList()
        return runCatching {
            json.decodeFromString<List<Conversation>>(conversationsFile.readText())
        }.getOrElse { emptyList() }
    }

    fun saveConversations(conversations: List<Conversation>) {
        runCatching { conversationsFile.writeText(json.encodeToString(conversations)) }
    }

    fun workspaceDir(path: String): File {
        val dir = if (path.isBlank()) defaultWorkspace else File(path)
        if (!dir.exists()) dir.mkdirs()
        return dir
    }
}
