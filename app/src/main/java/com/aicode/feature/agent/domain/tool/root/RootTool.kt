package com.aicode.feature.agent.domain.tool.root

import com.aicode.core.util.FileLogger
import com.aicode.feature.agent.domain.container.BoundedOutput
import com.aicode.feature.agent.domain.tool.AgentTool
import com.aicode.feature.agent.domain.tool.ParameterType
import com.aicode.feature.agent.domain.tool.ToolCapability
import com.aicode.feature.agent.domain.tool.ToolParameter
import com.aicode.feature.agent.domain.tool.ToolResult
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import java.util.concurrent.TimeUnit
import javax.inject.Inject

/**
 * 以 root（su）身份在宿主 Android 系统上执行命令的工具。
 *
 * 设备需已获取 root（如 Magisk / KernelSU / APatch）并在首次调用时授权 su。
 * 可操作 `/data`、`/system`、`/sdcard` 等全部设备文件，以及 `pm`/`am`/`settings`/`cmd` 等系统命令，
 * 实现完整设备权限：管理应用与账号数据、修改系统设置、环境与文件系统。
 * 未 root 时返回明确提示，可改用 Shizuku 工具（adb shell 身份）。
 */
class RootTool @Inject constructor() : AgentTool() {
    private companion object {
        const val TAG = "RootTool"
        const val DEFAULT_TIMEOUT_SECONDS = 120L
        const val MAX_TIMEOUT_SECONDS = 1_800L
    }

    override val name = "Root"

    override val description =
        "以 root（su）身份在宿主 Android 系统上执行 shell 命令，拥有设备完整权限：读写全部设备文件" +
            "（含 /data、/system、/sdcard）、修改系统设置与环境、管理应用数据与账号。" +
            "设备需已 root 并授予 su；未 root 时请改用 Shizuku 工具。"

    override val capabilities = setOf(ToolCapability.EXECUTE_COMMANDS)

    override val parameters: Map<String, ToolParameter> = mapOf(
        "command" to ToolParameter(
            name = "command",
            type = ParameterType.STRING,
            description = "要以 root 身份执行的 Shell 命令",
            required = true
        ),
        "timeout" to ToolParameter(
            name = "timeout",
            type = ParameterType.INTEGER,
            description = "命令最长执行时间（秒），默认 $DEFAULT_TIMEOUT_SECONDS，上限 $MAX_TIMEOUT_SECONDS。",
            required = false
        )
    )

    override suspend fun execute(args: Map<String, JsonElement>): ToolResult {
        val command = args["command"]?.jsonPrimitive?.contentOrNull.orEmpty().trim()
        if (command.isEmpty()) return ToolResult.Error("缺少必需参数：command")
        val seconds = (args["timeout"]?.jsonPrimitive?.longOrNull ?: DEFAULT_TIMEOUT_SECONDS)
            .coerceIn(1L, MAX_TIMEOUT_SECONDS)
        return withContext(Dispatchers.IO) {
            try {
                FileLogger.d(TAG, "Root exec (timeout=${seconds}s): $command")
                val process = ProcessBuilder("su", "-c", command)
                    .redirectErrorStream(true)
                    .start()
                val output = BoundedOutput()
                val reader = Thread {
                    runCatching {
                        process.inputStream.bufferedReader(Charsets.UTF_8).use { r ->
                            val buf = CharArray(4096)
                            while (true) {
                                val n = r.read(buf)
                                if (n < 0) break
                                output.append(String(buf, 0, n))
                            }
                        }
                    }
                }.apply { isDaemon = true; start() }
                val finished = process.waitFor(seconds, TimeUnit.SECONDS)
                if (!finished) {
                    process.destroyForcibly()
                    reader.join(500)
                    return@withContext ToolResult.Error(
                        "Root 命令超时（${seconds}s）已终止。\n输出：\n${output.build()}"
                    )
                }
                reader.join(1_000)
                val exit = process.exitValue()
                val text = output.build().trimEnd()
                if (exit != 0 && text.contains("not found", ignoreCase = true) && text.contains("su")) {
                    return@withContext ToolResult.Error(
                        "未找到 su。设备未 root 或未授予本应用 root 权限；可改用 Shizuku 工具，或为设备安装 Magisk/KernelSU 后重试。",
                        code = "ROOT_NOT_AVAILABLE"
                    )
                }
                ToolResult.Success(JsonPrimitive(buildString {
                    append("退出码：$exit")
                    if (text.isNotEmpty()) append("\n输出：\n").append(text) else append("\n（无输出）")
                }))
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                FileLogger.e(TAG, "Root exec 失败: $command", e)
                ToolResult.Error(
                    "Root 执行失败：${e.message ?: e.javaClass.simpleName}。设备可能未 root（缺少 su），可改用 Shizuku 工具。",
                    code = "ROOT_EXEC_FAILED"
                )
            }
        }
    }
}
