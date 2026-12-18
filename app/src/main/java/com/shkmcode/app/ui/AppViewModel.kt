package com.shkmcode.app.ui

import android.app.Application
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.shkmcode.app.agent.AgentEngine
import com.shkmcode.app.agent.WorkspaceTools
import com.shkmcode.app.core.AppSettings
import com.shkmcode.app.core.ChatMessage
import com.shkmcode.app.core.Conversation
import com.shkmcode.app.core.ProviderConfig
import com.shkmcode.app.data.AppRepository
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import java.io.File
import java.util.UUID

class AppViewModel(app: Application) : AndroidViewModel(app) {

    private val repo = AppRepository(app)

    var settings by mutableStateOf(repo.loadSettings())
        private set

    val conversations = mutableStateListOf<Conversation>()

    var activeConversationId by mutableStateOf<String?>(null)
        private set

    /** 正在流式生成的 assistant 文本 */
    var streamingText by mutableStateOf("")
        private set

    var running by mutableStateOf(false)
        private set

    var statusText by mutableStateOf("")
        private set

    var errorText by mutableStateOf<String?>(null)
        private set

    private var runJob: Job? = null

    private val tools = WorkspaceTools { repo.workspaceDir(settings.workspacePath) }
    private val engine = AgentEngine(tools)

    init {
        conversations.addAll(repo.loadConversations().sortedByDescending { it.updatedAt })
        activeConversationId = conversations.firstOrNull()?.id
    }

    val activeConversation: Conversation?
        get() = conversations.firstOrNull { it.id == activeConversationId }

    val activeProvider: ProviderConfig
        get() = settings.providers.firstOrNull { it.id == settings.activeProviderId }
            ?: settings.providers.firstOrNull()
            ?: ProviderConfig(id = "none", name = "未配置", baseUrl = "")

    fun workspaceDir(): File = repo.workspaceDir(settings.workspacePath)

    // ---------------- 对话 ----------------

    fun newConversation() {
        if (running) stop()
        val conv = Conversation(id = UUID.randomUUID().toString(), title = "新对话")
        conversations.add(0, conv)
        activeConversationId = conv.id
        persist()
    }

    fun selectConversation(id: String) {
        if (running) stop()
        activeConversationId = id
    }

    fun deleteConversation(id: String) {
        if (running && activeConversationId == id) stop()
        conversations.removeAll { it.id == id }
        if (activeConversationId == id) activeConversationId = conversations.firstOrNull()?.id
        persist()
    }

    fun clearMessages() {
        val id = activeConversationId ?: return
        if (running) stop()
        updateConversation(id) { it.copy(messages = emptyList(), updatedAt = System.currentTimeMillis()) }
        persist()
    }

    fun dismissError() {
        errorText = null
    }

    fun sendMessage(text: String) {
        val prompt = text.trim()
        if (prompt.isEmpty() || running) return
        val convId = activeConversationId ?: run {
            val conv = Conversation(id = UUID.randomUUID().toString(), title = "新对话")
            conversations.add(0, conv)
            activeConversationId = conv.id
            conv.id
        }
        val provider = activeProvider
        if (provider.baseUrl.isBlank() || provider.model.isBlank()) {
            errorText = "请先在“设置”中配置服务商的 Base URL 与模型名称"
            return
        }
        val userMessage = ChatMessage(role = "user", content = prompt)
        updateConversation(convId) { conv ->
            val title = if (conv.messages.none { it.role == "user" }) {
                prompt.lineSequence().firstOrNull()?.take(24).orEmpty().ifBlank { "新对话" }
            } else conv.title
            conv.copy(title = title, messages = conv.messages + userMessage, updatedAt = System.currentTimeMillis())
        }
        persist()

        errorText = null
        streamingText = ""
        statusText = ""
        running = true
        val history = conversations.first { it.id == convId }.messages
        val workspace = workspaceDir()
        val systemPrompt = buildString {
            append(settings.systemPrompt.trim())
            append("\n\n当前工作区路径：")
            append(workspace.absolutePath)
            append("\n工作区内文件请使用相对路径调用工具。")
        }
        val maxSteps = settings.maxAgentSteps
        val tempProvider = provider

        runJob = viewModelScope.launch {
            var partial = ""
            try {
                val result = engine.run(tempProvider, systemPrompt, history, maxSteps) { event ->
                    when (event) {
                        is AgentEngine.Event.Delta -> {
                            partial += event.text
                            streamingText = partial
                        }
                        is AgentEngine.Event.Message -> {
                            if (event.message.role == "assistant") {
                                partial = ""
                                streamingText = ""
                            }
                            statusText = ""
                            appendMessage(convId, event.message)
                        }
                        is AgentEngine.Event.ToolStart -> {
                            statusText = "正在执行工具：${event.name}"
                        }
                    }
                }
                if (result.isEmpty()) {
                    // 理论上不会发生，保底
                    errorText = "模型没有返回任何内容"
                }
            } catch (ce: CancellationException) {
                if (partial.isNotBlank()) {
                    appendMessage(convId, ChatMessage(role = "assistant", content = partial))
                }
                throw ce
            } catch (t: Throwable) {
                if (partial.isNotBlank()) {
                    appendMessage(convId, ChatMessage(role = "assistant", content = partial))
                    partial = ""
                }
                errorText = t.message ?: t.javaClass.simpleName
            } finally {
                running = false
                streamingText = ""
                statusText = ""
                persist()
            }
        }
    }

    fun stop() {
        runJob?.cancel()
        runJob = null
    }

    private fun appendMessage(convId: String, message: ChatMessage) {
        updateConversation(convId) {
            it.copy(messages = it.messages + message, updatedAt = System.currentTimeMillis())
        }
        persist()
    }

    private fun updateConversation(id: String, transform: (Conversation) -> Conversation) {
        val index = conversations.indexOfFirst { it.id == id }
        if (index >= 0) conversations[index] = transform(conversations[index])
    }

    private fun persist() {
        val snapshot = conversations.toList()
        viewModelScope.launch(Dispatchers.IO) { repo.saveConversations(snapshot) }
    }

    // ---------------- 设置 ----------------

    fun updateProvider(provider: ProviderConfig) {
        val list = settings.providers.toMutableList()
        val index = list.indexOfFirst { it.id == provider.id }
        if (index >= 0) list[index] = provider else list.add(provider)
        val active = if (settings.providers.none { it.id == settings.activeProviderId }) {
            list.firstOrNull()?.id.orEmpty()
        } else settings.activeProviderId
        updateSettings(settings.copy(providers = list, activeProviderId = active))
    }

    fun addProvider() {
        val id = "custom_" + UUID.randomUUID().toString().take(8)
        val provider = ProviderConfig(
            id = id,
            name = "自定义服务商",
            baseUrl = "https://api.example.com/v1",
            model = "",
        )
        updateSettings(settings.copy(providers = settings.providers + provider))
    }

    fun deleteProvider(id: String) {
        val remaining = settings.providers.filterNot { it.id == id }
        if (remaining.isEmpty()) return
        val active = if (settings.activeProviderId == id) remaining.first().id else settings.activeProviderId
        updateSettings(settings.copy(providers = remaining, activeProviderId = active))
    }

    fun setActiveProvider(id: String) {
        if (settings.providers.none { it.id == id }) return
        updateSettings(settings.copy(activeProviderId = id))
    }

    fun updateSystemPrompt(prompt: String) {
        updateSettings(settings.copy(systemPrompt = prompt))
    }

    fun updateMaxSteps(steps: Int) {
        updateSettings(settings.copy(maxAgentSteps = steps.coerceIn(1, 50)))
    }

    fun updateWorkspacePath(path: String) {
        val trimmed = path.trim()
        val dir = repo.workspaceDir(trimmed)
        updateSettings(settings.copy(workspacePath = dir.absolutePath))
    }

    private fun updateSettings(newSettings: AppSettings) {
        settings = newSettings
        viewModelScope.launch(Dispatchers.IO) { repo.saveSettings(newSettings) }
    }

    // ---------------- 工作区文件 ----------------

    fun listWorkspace(path: String): List<WsEntry> {
        val root = workspaceDir().canonicalFile
        val dir = resolveInWorkspace(root, path) ?: return emptyList()
        if (!dir.isDirectory) return emptyList()
        return dir.listFiles()?.sortedWith(compareBy({ !it.isDirectory }, { it.name.lowercase() }))
            ?.map { WsEntry(relativePath(root, it), it.name, it.isDirectory, if (it.isFile) it.length() else 0L) }
            .orEmpty()
    }

    fun readWorkspaceFile(path: String): Result<String> = runCatching {
        val root = workspaceDir().canonicalFile
        val file = resolveInWorkspace(root, path) ?: error("路径超出工作区范围")
        if (!file.isFile) error("文件不存在")
        if (file.length() > 512_000) error("文件过大（>500KB），暂不支持在应用内编辑")
        file.readText(Charsets.UTF_8)
    }

    fun writeWorkspaceFile(path: String, content: String): Result<Unit> = runCatching {
        val root = workspaceDir().canonicalFile
        val file = resolveInWorkspace(root, path) ?: error("路径超出工作区范围")
        file.parentFile?.mkdirs()
        file.writeText(content, Charsets.UTF_8)
    }

    fun deleteWorkspaceEntry(path: String): Result<Unit> = runCatching {
        val root = workspaceDir().canonicalFile
        val file = resolveInWorkspace(root, path) ?: error("路径超出工作区范围")
        if (file == root) error("不能删除工作区根目录")
        file.deleteRecursively()
    }

    fun createWorkspaceDir(path: String) {
        val root = workspaceDir().canonicalFile
        val dir = resolveInWorkspace(root, path) ?: return
        dir.mkdirs()
    }

    private fun resolveInWorkspace(root: File, path: String): File? {
        val clean = path.trim().trimStart('/', '\\').ifBlank { "." }
        val target = File(root, clean).canonicalFile
        val rootPath = root.path
        if (target.path != rootPath && !target.path.startsWith(rootPath + File.separator)) return null
        return target
    }

    private fun relativePath(root: File, file: File): String {
        val rootPath = root.path
        return file.path.removePrefix(rootPath).removePrefix(File.separator).ifBlank { "." }
    }

    override fun onCleared() {
        runJob?.cancel()
        super.onCleared()
    }
}

data class WsEntry(
    val path: String,
    val name: String,
    val isDirectory: Boolean,
    val size: Long,
)
