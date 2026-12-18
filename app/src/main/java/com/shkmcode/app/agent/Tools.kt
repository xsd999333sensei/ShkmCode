package com.shkmcode.app.agent

import com.shkmcode.app.llm.ToolSpec
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.add
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import java.io.File
import java.util.concurrent.TimeUnit

/**
 * 工作区工具集：所有路径都限制在 workspace 根目录内。
 * 对应参考仓库：AiCode / AndroidHarness / antigem 的 file/explorer/container 工具集。
 */
class WorkspaceTools(private val workspaceProvider: () -> File) {

    fun specs(): List<ToolSpec> = listOf(
        ToolSpec(
            name = "list_dir",
            description = "列出工作区某个目录下的文件和子目录。path 为空或 . 表示工作区根目录。",
            parameters = buildJsonObject {
                put("type", "object")
                putJsonObject("properties") {
                    putJsonObject("path") {
                        put("type", "string")
                        put("description", "相对工作区的目录路径，如 . 或 app/src")
                    }
                }
            },
        ),
        ToolSpec(
            name = "read_file",
            description = "读取工作区内的文本文件内容，可指定起始行和最大行数。",
            parameters = buildJsonObject {
                put("type", "object")
                putJsonObject("properties") {
                    putJsonObject("path") {
                        put("type", "string")
                        put("description", "相对工作区的文件路径")
                    }
                    putJsonObject("offset") {
                        put("type", "integer")
                        put("description", "起始行号，从 1 开始，默认 1")
                    }
                    putJsonObject("limit") {
                        put("type", "integer")
                        put("description", "最多读取的行数，默认 400")
                    }
                }
                putJsonArray("required") { add("path") }
            },
        ),
        ToolSpec(
            name = "write_file",
            description = "在工作区内创建或覆盖写入文本文件（会自动创建父目录）。",
            parameters = buildJsonObject {
                put("type", "object")
                putJsonObject("properties") {
                    putJsonObject("path") {
                        put("type", "string")
                        put("description", "相对工作区的文件路径")
                    }
                    putJsonObject("content") {
                        put("type", "string")
                        put("description", "完整的文件内容")
                    }
                }
                putJsonArray("required") { add("path"); add("content") }
            },
        ),
        ToolSpec(
            name = "replace_in_file",
            description = "在文件内把 old_text 精确替换为 new_text，old_text 必须在文件中唯一出现。",
            parameters = buildJsonObject {
                put("type", "object")
                putJsonObject("properties") {
                    putJsonObject("path") {
                        put("type", "string")
                        put("description", "相对工作区的文件路径")
                    }
                    putJsonObject("old_text") {
                        put("type", "string")
                        put("description", "要被替换的原文（需唯一）")
                    }
                    putJsonObject("new_text") {
                        put("type", "string")
                        put("description", "替换后的新文本")
                    }
                }
                putJsonArray("required") { add("path"); add("old_text"); add("new_text") }
            },
        ),
        ToolSpec(
            name = "search_files",
            description = "在工作区内按正则/关键词搜索文本文件，返回匹配的文件、行号和内容。",
            parameters = buildJsonObject {
                put("type", "object")
                putJsonObject("properties") {
                    putJsonObject("pattern") {
                        put("type", "string")
                        put("description", "要搜索的文本或正则表达式")
                    }
                    putJsonObject("path") {
                        put("type", "string")
                        put("description", "搜索起点目录，默认 .")
                    }
                }
                putJsonArray("required") { add("pattern") }
            },
        ),
        ToolSpec(
            name = "web_fetch",
            description = "用 HTTP GET 获取在线网页或文本内容（自动去除 HTML 标签，默认最多返回 12000 字符），可用于查阅在线文档或接口。",
            parameters = buildJsonObject {
                put("type", "object")
                putJsonObject("properties") {
                    putJsonObject("url") {
                        put("type", "string")
                        put("description", "http/https 开头的 URL")
                    }
                    putJsonObject("max_chars") {
                        put("type", "integer")
                        put("description", "最多返回的字符数，默认 12000，最大 30000")
                    }
                }
                putJsonArray("required") { add("url") }
            },
        ),
        ToolSpec(
            name = "run_command",
            description = "在工作区目录中以 sh -c 执行命令，返回标准输出和标准错误（合并），有超时限制。",
            parameters = buildJsonObject {
                put("type", "object")
                putJsonObject("properties") {
                    putJsonObject("command") {
                        put("type", "string")
                        put("description", "要执行的 shell 命令")
                    }
                    putJsonObject("timeout_sec") {
                        put("type", "integer")
                        put("description", "超时秒数，默认 60，最大 300")
                    }
                }
                putJsonArray("required") { add("command") }
            },
        ),
    )

    suspend fun execute(name: String, arguments: String): String = withContext(Dispatchers.IO) {
        runCatching {
            val args = parseArgs(arguments)
            when (name) {
                "list_dir" -> listDir(args["path"] ?: ".")
                "read_file" -> readFile(
                    path = args["path"] ?: error("缺少 path 参数"),
                    offset = args["offset"]?.toIntOrNull() ?: 1,
                    limit = args["limit"]?.toIntOrNull() ?: 400,
                )
                "write_file" -> writeFile(
                    path = args["path"] ?: error("缺少 path 参数"),
                    content = args["content"] ?: "",
                )
                "replace_in_file" -> replaceInFile(
                    path = args["path"] ?: error("缺少 path 参数"),
                    oldText = args["old_text"] ?: error("缺少 old_text 参数"),
                    newText = args["new_text"] ?: "",
                )
                "search_files" -> searchFiles(
                    pattern = args["pattern"] ?: error("缺少 pattern 参数"),
                    path = args["path"] ?: ".",
                )
                "web_fetch" -> webFetch(
                    url = args["url"] ?: error("缺少 url 参数"),
                    maxChars = (args["max_chars"]?.toIntOrNull() ?: 12000).coerceIn(500, 30000),
                )
                "run_command" -> runCommand(
                    command = args["command"] ?: error("缺少 command 参数"),
                    timeoutSec = (args["timeout_sec"]?.toLongOrNull() ?: 60L).coerceIn(1L, 300L),
                )
                else -> "错误：未知工具 $name"
            }
        }.getOrElse { "错误：${it.message ?: it.javaClass.simpleName}" }
    }

    private fun workspace(): File = workspaceProvider().let { if (!it.exists()) it.mkdirs(); it.canonicalFile }

    private fun resolve(path: String): File {
        val root = workspace()
        val normalized = path.trim().trimStart('/', '\\').ifBlank { "." }
        val target = File(root, normalized).canonicalFile
        val rootPath = root.path
        if (target.path != rootPath && !target.path.startsWith(rootPath + File.separator)) {
            error("路径超出工作区范围：$path")
        }
        return target
    }

    private fun relative(file: File): String {
        val rootPath = workspace().path
        return file.path.removePrefix(rootPath).removePrefix(File.separator).ifBlank { "." }
    }

    private fun listDir(path: String): String {
        val dir = resolve(path)
        if (!dir.exists()) error("目录不存在：$path")
        if (!dir.isDirectory) error("不是目录：$path")
        val children = dir.listFiles()?.sortedWith(compareBy({ !it.isDirectory }, { it.name.lowercase() })).orEmpty()
        if (children.isEmpty()) return "（空目录）"
        return buildString {
            appendLine("$path/")
            children.forEach { child ->
                if (child.isDirectory) {
                    appendLine("[目录] ${child.name}/")
                } else {
                    appendLine("[文件] ${child.name} (${child.length()} 字节)")
                }
            }
        }
    }

    private fun readFile(path: String, offset: Int, limit: Int): String {
        val file = resolve(path)
        if (!file.isFile) error("文件不存在：$path")
        val lines = runCatching { file.readLines(Charsets.UTF_8) }
            .getOrElse { error("读取失败（可能是二进制文件）：${it.message}") }
        val start = (offset.coerceAtLeast(1)) - 1
        if (start >= lines.size) return "（文件共 ${lines.size} 行，起始行超出范围）"
        val end = (start + limit.coerceIn(1, 2000)).coerceAtMost(lines.size)
        return buildString {
            for (i in start until end) {
                append("%4d | %s%n".format(i + 1, lines[i]))
            }
            if (end < lines.size) {
                appendLine()
                appendLine("（已截断：显示第 ${start + 1}-$end 行，共 ${lines.size} 行，可用 offset 继续读取）")
            }
        }
    }

    private fun writeFile(path: String, content: String): String {
        val file = resolve(path)
        if (file.isDirectory) error("目标是目录，不能写入：$path")
        file.parentFile?.mkdirs()
        file.writeText(content, Charsets.UTF_8)
        return "已写入 ${relative(file)}（${content.toByteArray(Charsets.UTF_8).size} 字节）"
    }

    private fun replaceInFile(path: String, oldText: String, newText: String): String {
        if (oldText.isEmpty()) error("old_text 不能为空")
        val file = resolve(path)
        if (!file.isFile) error("文件不存在：$path")
        val content = file.readText(Charsets.UTF_8)
        val first = content.indexOf(oldText)
        if (first < 0) error("文件中未找到 old_text：$path")
        if (content.indexOf(oldText, first + oldText.length) >= 0) error("old_text 在文件中出现多次，无法唯一替换：$path")
        file.writeText(content.replace(oldText, newText), Charsets.UTF_8)
        return "已替换 ${relative(file)}（1 处）"
    }

    private fun searchFiles(pattern: String, path: String): String {
        val root = resolve(path)
        if (!root.exists()) error("路径不存在：$path")
        val regex = runCatching { Regex(pattern) }.getOrElse { Regex(Regex.escape(pattern)) }
        val results = StringBuilder()
        var count = 0
        val maxResults = 60
        val skippedDirs = setOf(".git", ".gradle", "build", "node_modules", ".idea", "__pycache__", "dist")
        val maxFileSize = 1_000_000L

        fun scan(file: File) {
            if (count >= maxResults) return
            if (file.isDirectory) {
                if (file.name in skippedDirs) return
                file.listFiles()?.sortedBy { it.name }?.forEach { scan(it) }
                return
            }
            if (!file.isFile || file.length() > maxFileSize) return
            val text = runCatching { file.readText(Charsets.UTF_8) }.getOrNull() ?: return
            if (text.indexOf('\u0000') >= 0) return
            text.lineSequence().forEachIndexed { index, line ->
                if (count < maxResults && regex.containsMatchIn(line)) {
                    results.appendLine("${relative(file)}:${index + 1}: ${line.trim().take(300)}")
                    count++
                }
            }
        }
        if (root.isFile) scan(root) else root.listFiles()?.sortedBy { it.name }?.forEach { scan(it) }
        return if (count == 0) "未找到匹配项：$pattern" else results.toString().trimEnd()
    }

    private fun webFetch(url: String, maxChars: Int): String {
        val trimmed = url.trim()
        val uri = runCatching { java.net.URI(trimmed) }.getOrNull() ?: error("URL 格式无效")
        val scheme = uri.scheme?.lowercase()
        if (scheme != "http" && scheme != "https") error("只支持 http/https URL")
        val connection = (java.net.URL(trimmed).openConnection() as java.net.HttpURLConnection).apply {
            requestMethod = "GET"
            connectTimeout = 15_000
            readTimeout = 25_000
            instanceFollowRedirects = true
            setRequestProperty("User-Agent", "ShkmCode/0.4 (Android; OpenAI-compatible agent)")
            setRequestProperty("Accept", "text/html,application/json,text/plain;q=0.9,*/*;q=0.5")
        }
        return try {
            val status = connection.responseCode
            val stream = if (status in 200..299) connection.inputStream else connection.errorStream
            val raw = stream?.bufferedReader(Charsets.UTF_8)?.use { reader ->
                val sb = StringBuilder()
                val buf = CharArray(4096)
                while (true) {
                    val n = reader.read(buf)
                    if (n < 0) break
                    sb.append(buf, 0, n)
                    if (sb.length > 400_000) break
                }
                sb.toString()
            }.orEmpty()
            if (status !in 200..299) error("HTTP $status：${raw.take(200)}")
            val contentType = connection.contentType.orEmpty()
            val text = if (contentType.contains("html") || raw.trimStart().startsWith("<")) {
                stripHtml(raw)
            } else {
                raw.trim()
            }
            if (text.isEmpty()) "（页面内容为空）" else text.take(maxChars) +
                if (text.length > maxChars) "\n…（已截断至 $maxChars 字符）" else ""
        } finally {
            connection.disconnect()
        }
    }

    private fun stripHtml(html: String): String {
        var s = html.replace(Regex("(?is)<script[^>]*>.*?</script>"), " ")
        s = s.replace(Regex("(?is)<style[^>]*>.*?</style>"), " ")
        s = s.replace(Regex("(?is)<!--.*?-->"), " ")
        s = s.replace(Regex("(?i)<(br|/p|/div|/li|/h[1-6]|/tr)[^>]*>"), "\n")
        s = s.replace(Regex("(?s)<[^>]+>"), " ")
        s = s.replace("&nbsp;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">")
            .replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'")
        s = s.replace(Regex("[ \\t\\x0B\\f\\r]+"), " ")
        s = s.replace(Regex("\\n\\s*\\n+"), "\n\n")
        return s.trim()
    }

    private fun runCommand(command: String, timeoutSec: Long): String {
        val root = workspace()
        val process = ProcessBuilder("sh", "-c", command)
            .directory(root)
            .redirectErrorStream(true)
            .start()
        val output = StringBuilder()
        val readerThread = Thread {
            runCatching {
                process.inputStream.bufferedReader(Charsets.UTF_8).use { reader ->
                    val buffer = CharArray(4096)
                    while (true) {
                        val n = reader.read(buffer)
                        if (n < 0) break
                        synchronized(output) {
                            if (output.length < 60_000) output.append(buffer, 0, n)
                        }
                    }
                }
            }
        }.apply { isDaemon = true; start() }
        val finished = process.waitFor(timeoutSec, TimeUnit.SECONDS)
        if (!finished) {
            process.destroyForcibly()
            readerThread.join(500)
            return "命令超时（${timeoutSec}s）已终止。\n输出：\n${snapshot(output)}"
        }
        readerThread.join(1000)
        val exitCode = process.exitValue()
        val text = snapshot(output).trimEnd()
        return buildString {
            appendLine("退出码：$exitCode")
            if (text.isNotEmpty()) appendLine("输出：").append(text) else append("（无输出）")
        }
    }

    private fun snapshot(sb: StringBuilder): String = synchronized(sb) { sb.toString() }

    private fun parseArgs(arguments: String): Map<String, String> {
        val trimmed = arguments.trim()
        if (trimmed.isEmpty()) return emptyMap()
        val obj = runCatching { Json.parseToJsonElement(trimmed).jsonObject }
            .getOrElse { error("工具参数不是合法 JSON：${trimmed.take(120)}") }
        return obj.mapNotNull { (key, value) ->
            val primitive = value as? JsonPrimitive ?: return@mapNotNull null
            val text = primitive.contentOrNull ?: return@mapNotNull null
            key to text
        }.toMap()
    }
}
