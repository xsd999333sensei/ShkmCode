package com.shkmcode.app.core

import kotlinx.serialization.Serializable

/** 一条工具调用（OpenAI function calling 格式）。 */
@Serializable
data class ToolCall(
    val id: String,
    val name: String,
    val arguments: String,
)

/** 对话消息。role: system / user / assistant / tool */
@Serializable
data class ChatMessage(
    val role: String,
    val content: String = "",
    val toolCalls: List<ToolCall> = emptyList(),
    val toolCallId: String? = null,
    val name: String? = null,
    val createdAt: Long = System.currentTimeMillis(),
)

@Serializable
data class ProviderConfig(
    val id: String,
    val name: String,
    val baseUrl: String,
    val apiKey: String = "",
    val model: String = "",
    val temperature: Double = 0.2,
)

@Serializable
data class Conversation(
    val id: String,
    val title: String = "新对话",
    val createdAt: Long = System.currentTimeMillis(),
    val updatedAt: Long = System.currentTimeMillis(),
    val messages: List<ChatMessage> = emptyList(),
)

@Serializable
data class AppSettings(
    val providers: List<ProviderConfig> = defaultProviders(),
    val activeProviderId: String = "deepseek",
    val workspacePath: String = "",
    val systemPrompt: String = DEFAULT_SYSTEM_PROMPT,
    val maxAgentSteps: Int = 24,
)

const val DEFAULT_SYSTEM_PROMPT = """你是 ShkmCode，一个运行在 Android 手机上的 AI 编程助手。
你可以使用工具读写工作区文件、搜索代码并在工作区执行 shell 命令。
工作区之外的路径不可访问。修改代码前先阅读相关文件；执行命令后如实汇报结果。
回答使用用户提问的语言，涉及代码、命令和路径时保持原文。"""

fun defaultProviders(): List<ProviderConfig> = listOf(
    ProviderConfig(
        id = "deepseek",
        name = "DeepSeek",
        baseUrl = "https://api.deepseek.com/v1",
        model = "deepseek-chat",
    ),
    ProviderConfig(
        id = "openai",
        name = "OpenAI",
        baseUrl = "https://api.openai.com/v1",
        model = "gpt-4o-mini",
    ),
    ProviderConfig(
        id = "openrouter",
        name = "OpenRouter",
        baseUrl = "https://openrouter.ai/api/v1",
        model = "deepseek/deepseek-chat",
    ),
    ProviderConfig(
        id = "ollama",
        name = "Ollama（本地）",
        baseUrl = "http://127.0.0.1:11434/v1",
        model = "qwen2.5-coder:7b",
    ),
)
