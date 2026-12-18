package com.shkmcode.app.agent

import com.shkmcode.app.core.ChatMessage
import com.shkmcode.app.core.ProviderConfig
import com.shkmcode.app.llm.OpenAiClient
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/**
 * Agent 循环：流式请求模型 -> 若有 tool_calls 则逐个执行 -> 把结果回填为 tool 消息 -> 继续请求，
 * 直到模型不再调用工具或达到步数上限。
 * 参考：AiCode feature/agent、AndroidHarness AgentEngine、antigem 的 agent 运行时。
 */
class AgentEngine(private val tools: WorkspaceTools) {

    sealed interface Event {
        data class Delta(val text: String) : Event
        data class Message(val message: ChatMessage) : Event
        data class ToolStart(val callId: String, val name: String, val arguments: String) : Event
    }

    suspend fun run(
        provider: ProviderConfig,
        systemPrompt: String,
        history: List<ChatMessage>,
        maxSteps: Int,
        onEvent: suspend (Event) -> Unit,
    ): List<ChatMessage> {
        // 事件统一回到主线程更新 UI 状态
        suspend fun emit(event: Event) = withContext(Dispatchers.Main.immediate) { onEvent(event) }
        val newMessages = mutableListOf<ChatMessage>()
        val requestMessages = mutableListOf<ChatMessage>()
        requestMessages += ChatMessage(role = "system", content = systemPrompt)
        requestMessages += history
        val client = OpenAiClient(provider)
        val specs = tools.specs()

        var step = 0
        while (step < maxSteps.coerceIn(1, 50)) {
            step++
            val result = client.streamChat(requestMessages, specs) { delta ->
                emit(Event.Delta(delta))
            }
            val assistant = ChatMessage(
                role = "assistant",
                content = result.content,
                toolCalls = result.toolCalls,
            )
            newMessages += assistant
            requestMessages += assistant
            emit(Event.Message(assistant))

            if (result.toolCalls.isEmpty()) break

            for (call in result.toolCalls) {
                emit(Event.ToolStart(call.id, call.name, call.arguments))
                val output = tools.execute(call.name, call.arguments)
                val toolMessage = ChatMessage(
                    role = "tool",
                    content = output,
                    toolCallId = call.id,
                    name = call.name,
                )
                newMessages += toolMessage
                requestMessages += toolMessage
                emit(Event.Message(toolMessage))
            }
        }
        return newMessages
    }
}
