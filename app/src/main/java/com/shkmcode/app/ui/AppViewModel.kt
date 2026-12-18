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
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.util.UUID
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject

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

    // ---------------- 终端状态 ----------------
    val terminalLines = mutableStateListOf<TerminalLine>()
    var terminalCwd by mutableStateOf("") // 相对工作区的当前目录
        private set
    var terminalRunning by mutableStateOf(false)
        private set

    private var runJob: Job? = null

    private val tools = WorkspaceTools { repo.workspaceDir(settings.workspacePath) }
    private val engine = AgentEngine(tools)

    /** 真实 PTY 终端会话控制器（Termux 终端组件） */
    val terminalController: LocalTerminalController by lazy { LocalTerminalController(getApplication()) }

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
        val userMessage = ChatMessage(role = "user", content = prompt)
        updateConversation(convId) { conv ->
            val title = if (conv.messages.none { it.role == "user" }) {
                prompt.lineSequence().firstOrNull()?.take(24).orEmpty().ifBlank { "新对话" }
            } else conv.title
            conv.copy(title = title, messages = conv.messages + userMessage, updatedAt = System.currentTimeMillis())
        }
        persist()
        startAgent(convId)
    }

    /** 重新生成：删除最后一条用户消息之后的所有消息，再重新运行 Agent。 */
    fun regenerateLast() {
        if (running) return
        val conv = activeConversation ?: return
        val lastUserIndex = conv.messages.indexOfLast { it.role == "user" }
        if (lastUserIndex < 0) return
        val kept = conv.messages.subList(0, lastUserIndex + 1).toList()
        updateConversation(conv.id) { it.copy(messages = kept, updatedAt = System.currentTimeMillis()) }
        persist()
        startAgent(conv.id)
    }

    private fun startAgent(convId: String) {
        val provider = activeProvider
        if (provider.baseUrl.isBlank() || provider.model.isBlank()) {
            errorText = "请先在“设置”中配置服务商的 Base URL 与模型名称"
            return
        }
        errorText = null
        streamingText = ""
        statusText = ""
        running = true
        val history = conversations.first { it.id == convId }.messages
        val workspace = workspaceDir()
        val (keptHistory, omitted) = trimHistory(history, 48_000)
        val systemPrompt = buildString {
            append(settings.systemPrompt.trim())
            append("\n\n当前工作区路径：")
            append(workspace.absolutePath)
            append("\n工作区内文件请使用相对路径调用工具。")
            if (omitted > 0) {
                append("\n（上下文较长，已省略较早的 $omitted 条消息）")
            }
            val conventions = loadProjectConventions(workspace)
            if (conventions.isNotBlank()) {
                append("\n\n项目约定与说明（来自工作区文件，供参考）：\n")
                append(conventions)
            }
        }
        val maxSteps = settings.maxAgentSteps
        val tempProvider = provider

        runJob = viewModelScope.launch {
            var partial = ""
            try {
                val result = engine.run(tempProvider, systemPrompt, keptHistory, maxSteps) { event ->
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

    /** 按字符预算保留最近的消息；起点对齐到 user 消息，避免留下孤立的 tool 结果。 */
    private fun trimHistory(messages: List<ChatMessage>, budget: Int): Pair<List<ChatMessage>, Int> {
        if (messages.isEmpty()) return emptyList<ChatMessage>() to 0
        fun cost(m: ChatMessage) = m.content.length + m.toolCalls.sumOf { it.name.length + it.arguments.length } + 64
        val total = messages.sumOf { cost(it) }
        if (total <= budget) return messages to 0
        var acc = 0
        var start = messages.size
        for (i in messages.indices.reversed()) {
            val size = cost(messages[i])
            if (acc + size > budget && start < messages.size) break
            acc += size
            start = i
        }
        while (start < messages.size && messages[start].role != "user") start++
        if (start >= messages.size) start = messages.size - 1
        return messages.subList(start, messages.size).toList() to start
    }

    /** 读取工作区的 AGENTS.md / CLAUDE.md / README.md 等约定文件，注入系统提示词（参考 AiCode / rea）。 */
    private fun loadProjectConventions(workspace: File): String {
        val candidates = listOf("AGENTS.md", "CLAUDE.md", ".agents/AGENTS.md", ".shkmcode/AGENTS.md", "README.md")
        val sb = StringBuilder()
        val limit = 6000
        for (name in candidates) {
            if (sb.length >= limit) break
            val file = File(workspace, name)
            if (!file.isFile) continue
            val text = runCatching {
                if (file.length() > 200_000) file.bufferedReader().use { it.readText().take(3000) }
                else file.readText()
            }.getOrNull()?.trim().orEmpty()
            if (text.isEmpty()) continue
            val remaining = limit - sb.length
            sb.append("### ").append(name).append('\n')
            sb.append(text.take(remaining.coerceAtLeast(0)))
            if (text.length > remaining) sb.append("\n…（已截断）")
            sb.append("\n\n")
        }
        return sb.toString().trim()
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

    /** 从 OpenAI 兼容的 /models 接口拉取模型列表（参考 AiCode 的“拉取模型”）。 */
    suspend fun fetchModels(baseUrl: String, apiKey: String): Result<List<String>> = withContext(Dispatchers.IO) {
        runCatching {
            val clean = baseUrl.trim().trimEnd('/').removeSuffix("/chat/completions")
            if (clean.isBlank()) error("请先填写 Base URL")
            val connection = (URL("$clean/models").openConnection() as HttpURLConnection).apply {
                requestMethod = "GET"
                connectTimeout = 15_000
                readTimeout = 30_000
                setRequestProperty("Accept", "application/json")
                if (apiKey.isNotBlank()) setRequestProperty("Authorization", "Bearer $apiKey")
            }
            try {
                val status = connection.responseCode
                val stream = if (status in 200..299) connection.inputStream else connection.errorStream
                val body = stream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
                if (status !in 200..299) error("HTTP $status：${body.replace('\n', ' ').take(160)}")
                val root = runCatching { Json.parseToJsonElement(body).jsonObject }.getOrNull()
                    ?: error("返回内容不是合法 JSON")
                val array = (root["data"] as? JsonArray) ?: (root["models"] as? JsonArray)
                    ?: error("响应缺少 data 数组")
                array.mapNotNull { item ->
                    val obj = item as? JsonObject ?: return@mapNotNull null
                    (obj["id"] as? JsonPrimitive)?.contentOrNull
                        ?: (obj["name"] as? JsonPrimitive)?.contentOrNull
                }.distinct().sorted()
            } finally {
                connection.disconnect()
            }
        }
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

    fun createWorkspaceFile(path: String): Result<Unit> = writeWorkspaceFile(path, "")

    // ---------------- 内置终端 ----------------

    fun runTerminalCommand(raw: String) {
        val command = raw.trim()
        if (command.isEmpty() || terminalRunning) return
        terminalLines += TerminalLine("input", command)
        if (command == "clear") {
            terminalLines.clear()
            return
        }
        if (command == "cd" || command.startsWith("cd ")) {
            val arg = command.removePrefix("cd").trim().trim('"', '\'').ifBlank { "." }
            val root = workspaceDir().canonicalFile
            val target = resolveInWorkspace(root, if (arg.startsWith("/")) arg.trimStart('/') else joinPath(terminalCwd, arg))
            if (target == null || !target.isDirectory) {
                terminalLines += TerminalLine("error", "cd: 目录不存在：$arg")
            } else {
                terminalCwd = relativePath(root, target).let { if (it == ".") "" else it }
            }
            return
        }
        terminalRunning = true
        val cwdRelative = terminalCwd
        viewModelScope.launch {
            val root = workspaceDir().canonicalFile
            val dir = resolveInWorkspace(root, cwdRelative) ?: root
            val output = withContext(Dispatchers.IO) { execShell(command, dir) }
            terminalLines += TerminalLine("output", output)
            while (terminalLines.size > 400) terminalLines.removeAt(0)
            terminalRunning = false
        }
    }

    fun clearTerminal() {
        terminalLines.clear()
    }

    private fun joinPath(base: String, arg: String): String {
        val parts = (base.split('/').filter { it.isNotBlank() } + arg.split('/')).toMutableList()
        val out = ArrayDeque<String>()
        for (part in parts) {
            when (part) {
                "", "." -> {}
                ".." -> if (out.isNotEmpty()) out.removeLast()
                else -> out.addLast(part)
            }
        }
        return out.joinToString("/")
    }

    private fun execShell(command: String, dir: File): String {
        return runCatching {
            val process = ProcessBuilder("sh", "-c", command)
                .directory(dir)
                .redirectErrorStream(true)
                .start()
            val output = StringBuilder()
            val reader = Thread {
                runCatching {
                    process.inputStream.bufferedReader(Charsets.UTF_8).use { r ->
                        val buf = CharArray(4096)
                        while (true) {
                            val n = r.read(buf)
                            if (n < 0) break
                            synchronized(output) {
                                if (output.length < 80_000) output.append(buf, 0, n)
                            }
                        }
                    }
                }
            }.apply { isDaemon = true; start() }
            val finished = process.waitFor(120, TimeUnit.SECONDS)
            if (!finished) {
                process.destroyForcibly()
                reader.join(500)
                val text = synchronized(output) { output.toString() }.trimEnd()
                return@runCatching "命令超时（120s）已终止。" + if (text.isNotEmpty()) "\n$text" else ""
            }
            reader.join(1000)
            val text = synchronized(output) { output.toString() }.trimEnd()
            val exit = process.exitValue()
            when {
                text.isEmpty() && exit == 0 -> ""
                text.isEmpty() -> "[退出码 $exit]"
                exit == 0 -> text
                else -> "$text\n[退出码 $exit]"
            }
        }.getOrElse { "执行失败：${it.message ?: it.javaClass.simpleName}" }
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

data class TerminalLine(
    val kind: String, // input / output / error
    val text: String,
)
