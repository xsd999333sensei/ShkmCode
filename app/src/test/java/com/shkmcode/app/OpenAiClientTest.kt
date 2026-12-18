package com.shkmcode.app

import com.shkmcode.app.llm.OpenAiClient
import org.junit.Assert.assertEquals
import org.junit.Test

class OpenAiClientTest {

    @Test
    fun `chat endpoint appends path once`() {
        assertEquals(
            "https://api.deepseek.com/v1/chat/completions",
            OpenAiClient.chatEndpoint("https://api.deepseek.com/v1"),
        )
        assertEquals(
            "https://api.deepseek.com/v1/chat/completions",
            OpenAiClient.chatEndpoint("https://api.deepseek.com/v1/"),
        )
        assertEquals(
            "https://example.com/chat/completions",
            OpenAiClient.chatEndpoint("https://example.com/chat/completions"),
        )
    }

    @Test
    fun `extract error message from openai error body`() {
        val body = """{"error":{"message":"invalid api key","type":"auth_error"}}"""
        assertEquals("invalid api key", OpenAiClient.extractErrorMessage(body))
    }

    @Test
    fun `extract error message falls back to raw body`() {
        assertEquals("gateway timeout", OpenAiClient.extractErrorMessage("gateway timeout"))
    }
}
