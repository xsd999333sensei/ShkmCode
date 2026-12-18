package com.shkmcode.app.llm

import com.shkmcode.app.core.ChatMessage
import com.shkmcode.app.core.ProviderConfig
import com.shkmcode.app.core.ToolCall
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.addJsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import java.net.HttpURLConnection
import java.net.URL

/** 工具声明，转换成 OpenAI tools JSON。 */
data class ToolSpec(
    val name: String,
    val description: String,
    val parameters: JsonObject,
)

data class ChatResult(
    val content: String,
    val toolCalls: List<ToolCall>,
)

/**
 * 最小可用的 OpenAI 兼容 Chat Completions 流式客户端（纯 HttpURLConnection，无第三方网络库）。
 * 支持 content 增量与 function calling 的 tool_calls 增量拼接。
 * 不会把 API Key 写进日志或错误信息。
 */
class OpenAiClient(private val config: ProviderConfig) {

    suspend fun streamChat(
        messages: List<ChatMessage>,
        tools: List<ToolSpec>,
        onDelta: suspend (String) -> Unit,
    ): ChatResult = withContext(Dispatchers.IO) {
        val payload = buildPayload(messages, tools)
        val connection = (URL(chatEndpoint(config.baseUrl)).openConnection() as HttpURLConnection).apply {
            requestMethod = "POST"
            connectTimeout = 20_000
            readTimeout = 300_000
            doOutput = true
            useCaches = false
            setRequestProperty("Content-Type", "application/json; charset=utf-8")
            setRequestProperty("Accept", "text/event-stream")
            if (config.apiKey.isNotBlank()) {
                setRequestProperty("Authorization", "Bearer ${config.apiKey}")
            }
        }
        try {
            connection.outputStream.use { it.write(payload.toString().toByteArray(Charsets.UTF_8)) }
            val status = connection.responseCode
            if (status !in 200..299) {
                val body = connection.errorStream?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }.orEmpty()
                error("模型接口 HTTP $status：${extractErrorMessage(body)}")
            }
            val contentType = connection.contentType.orEmpty()
            // 有些兼容服务忽略 stream=true 直接返回普通 JSON
            if (contentType.contains("application/json") && !contentType.contains("event-stream")) {
                val body = connection.inputStream.bufferedReader(Charsets.UTF_8).use { it.readText() }
                val parsed = parseNonStream(body)
                if (parsed.content.isNotEmpty()) onDelta(parsed.content)
                return@withContext parsed
            }
            val content = StringBuilder()
            val toolAccum = sortedMapOf<Int, ToolAccum>()
            connection.inputStream.bufferedReader(Charsets.UTF_8).use { reader ->
                while (true) {
                    currentCoroutineContext().ensureActive()
                    val line = reader.readLine() ?: break
                    val trimmed = line.trim()
                    if (trimmed.isEmpty() || trimmed.startsWith(":")) continue
                    if (!trimmed.startsWith("data:")) continue
                    val data = trimmed.removePrefix("data:").trim()
                    if (data == "[DONE]") break
                    val root = runCatching { Json.parseToJsonElement(data).jsonObject }.getOrNull() ?: continue
                    // 兼容服务在流中返回错误对象
                    val error = root["error"] as? JsonObject
                    if (error != null) {
                        val message = (error["message"] as? JsonPrimitive)?.contentOrNull ?: "流式响应返回错误"
                        error(message)
                    }
                    val choice = (root["choices"] as? JsonArray)?.firstOrNull()?.jsonObject ?: continue
                    val delta = choice["delta"] as? JsonObject ?: continue
                    val contentDelta = (delta["content"] as? JsonPrimitive)?.contentOrNull
                    if (!contentDelta.isNullOrEmpty()) {
                        content.append(contentDelta)
                        onDelta(contentDelta)
                    }
                    val toolCallsDelta = delta["tool_calls"] as? JsonArray
                    if (toolCallsDelta != null) {
                        for (item in toolCallsDelta) {
                            val obj = item as? JsonObject ?: continue
                            val index = (obj["index"] as? JsonPrimitive)?.contentOrNull?.toIntOrNull()
                                ?: toolAccum.size
                            val accum = toolAccum.getOrPut(index) { ToolAccum() }
                            (obj["id"] as? JsonPrimitive)?.contentOrNull?.takeIf { it.isNotBlank() }?.let { accum.id = it }
                            val fn = obj["function"] as? JsonObject
                            if (fn != null) {
                                (fn["name"] as? JsonPrimitive)?.contentOrNull?.takeIf { it.isNotBlank() }?.let { accum.name += it }
                                (fn["arguments"] as? JsonPrimitive)?.contentOrNull?.let { accum.arguments += it }
                            }
                        }
                    }
                }
            }
            val calls = toolAccum.values
                .filter { it.name.isNotBlank() }
                .mapIndexed { i, acc ->
                    ToolCall(
                        id = acc.id.ifBlank { "call_${System.currentTimeMillis()}_$i" },
                        name = acc.name,
                        arguments = acc.arguments.ifBlank { "{}" },
                    )
                }
            ChatResult(content.toString(), calls)
        } finally {
            connection.disconnect()
        }
    }

    private fun buildPayload(messages: List<ChatMessage>, tools: List<ToolSpec>): JsonObject = buildJsonObject {
        put("model", config.model)
        put("temperature", config.temperature)
        put("stream", true)
        putJsonArray("messages") {
            messages.forEach { message ->
                addJsonObject {
                    put("role", message.role)
                    when (message.role) {
                        "tool" -> {
                            put("content", message.content)
                            message.toolCallId?.let { put("tool_call_id", it) }
                            message.name?.let { put("name", it) }
                        }
                        "assistant" -> {
                            put("content", message.content.ifEmpty { "" })
                            if (message.toolCalls.isNotEmpty()) {
                                putJsonArray("tool_calls") {
                                    message.toolCalls.forEach { call ->
                                        addJsonObject {
                                            put("id", call.id)
                                            put("type", "function")
                                            put("function", buildJsonObject {
                                                put("name", call.name)
                                                put("arguments", call.arguments)
                                            })
                                        }
                                    }
                                }
                            }
                        }
                        else -> put("content", message.content)
                    }
                }
            }
        }
        if (tools.isNotEmpty()) {
            putJsonArray("tools") {
                tools.forEach { tool ->
                    addJsonObject {
                        put("type", "function")
                        put("function", buildJsonObject {
                            put("name", tool.name)
                            put("description", tool.description)
                            put("parameters", tool.parameters)
                        })
                    }
                }
            }
        }
    }

    private fun parseNonStream(body: String): ChatResult {
        val root = runCatching { Json.parseToJsonElement(body).jsonObject }.getOrNull()
            ?: error("模型响应不是合法 JSON：${body.take(200)}")
        val message = (root["choices"] as? JsonArray)?.firstOrNull()?.jsonObject?.get("message")?.jsonObject
            ?: error("模型响应缺少 message")
        val content = (message["content"] as? JsonPrimitive)?.contentOrNull.orEmpty()
        val calls = (message["tool_calls"] as? JsonArray)?.mapNotNull { item ->
            val obj = item as? JsonObject ?: return@mapNotNull null
            val fn = obj["function"] as? JsonObject ?: return@mapNotNull null
            val name = (fn["name"] as? JsonPrimitive)?.contentOrNull ?: return@mapNotNull null
            val arguments = (fn["arguments"] as? JsonPrimitive)?.contentOrNull ?: "{}"
            val id = (obj["id"] as? JsonPrimitive)?.contentOrNull
            ToolCall(id ?: "call_${System.nanoTime()}", name, arguments)
        }.orEmpty()
        return ChatResult(content, calls)
    }

    private class ToolAccum {
        var id: String = ""
        var name: String = ""
        var arguments: String = ""
    }

    companion object {
        fun chatEndpoint(baseUrl: String): String {
            val clean = baseUrl.trim().trimEnd('/')
            return if (clean.endsWith("/chat/completions")) clean else "$clean/chat/completions"
        }

        fun extractErrorMessage(body: String): String {
            val fallback = body.trim().replace('\n', ' ').take(240).ifBlank { "空响应" }
            return runCatching {
                val root = Json.parseToJsonElement(body).jsonObject
                val error = root["error"] as? JsonObject
                val message = (error?.get("message") as? JsonPrimitive)?.contentOrNull
                    ?: (root["message"] as? JsonPrimitive)?.contentOrNull
                message?.take(240) ?: fallback
            }.getOrDefault(fallback)
        }
    }
}
