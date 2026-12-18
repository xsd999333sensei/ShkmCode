package com.shkmcode.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.shkmcode.app.ui.theme.ShkmColors
import kotlinx.coroutines.delay

private sealed interface MdBlock {
    data class Text(val raw: String) : MdBlock
    data class Code(val language: String, val code: String) : MdBlock
}

private fun parseMarkdown(source: String): List<MdBlock> {
    val blocks = mutableListOf<MdBlock>()
    val text = StringBuilder()
    val code = StringBuilder()
    var language: String? = null

    fun flushText() {
        if (text.isNotBlank()) blocks += MdBlock.Text(text.toString().trim('\n'))
        text.clear()
    }

    source.replace("\r\n", "\n").lines().forEach { line ->
        if (language == null) {
            val fence = line.trimStart()
            if (fence.startsWith("```")) {
                flushText()
                language = fence.removePrefix("```").trim()
                code.clear()
            } else {
                text.appendLine(line)
            }
        } else {
            if (line.trim() == "```") {
                blocks += MdBlock.Code(language, code.toString().trimEnd('\n'))
                language = null
                code.clear()
            } else {
                code.appendLine(line)
            }
        }
    }
    if (language != null) {
        // 未闭合的代码块也按代码展示
        blocks += MdBlock.Code(language, code.toString().trimEnd('\n'))
    } else {
        flushText()
    }
    return blocks
}

/** 轻量 Markdown 渲染：段落、标题、列表、粗体、行内代码、链接与代码块（含复制按钮）。 */
@Composable
fun MarkdownContent(
    text: String,
    modifier: Modifier = Modifier,
    textColor: Color = Color(0xFFE8F1F7),
) {
    val blocks = remember(text) { parseMarkdown(text) }
    Column(modifier = modifier, verticalArrangement = Arrangement.spacedBy(8.dp)) {
        blocks.forEach { block ->
            when (block) {
                is MdBlock.Text -> Text(
                    text = renderInline(block.raw, textColor),
                    fontSize = 15.sp,
                    lineHeight = 22.sp,
                    color = textColor,
                )
                is MdBlock.Code -> CodeBlock(block.language, block.code)
            }
        }
    }
}

private val inlineRegex = Regex("\\*\\*(.+?)\\*\\*|`([^`]+)`|\\[([^\\]]+)]\\(([^)]+)\\)")

private fun renderInline(source: String, textColor: Color): AnnotatedString = buildAnnotatedString {
    var index = 0
    source.lines().forEachIndexed { lineIndex, rawLine ->
        if (lineIndex > 0) append("\n")
        var line = rawLine
        val heading = Regex("^(#{1,4})\\s+").find(line)
        if (heading != null) {
            line = line.substring(heading.range.last + 1)
            pushStyle(SpanStyle(fontWeight = FontWeight.Bold, fontSize = 17.sp, color = ShkmColors.Primary))
            append(line)
            pop()
            return@forEachIndexed
        }
        val bullet = Regex("^(\\s*)[-*]\\s+").find(line)
        if (bullet != null) {
            line = bullet.groupValues[1] + "• " + line.substring(bullet.range.last + 1)
        }
        var cursor = 0
        inlineRegex.findAll(line).forEach { match ->
            if (match.range.first > cursor) append(line.substring(cursor, match.range.first))
            val bold = match.groups[1]?.value
            val inlineCode = match.groups[2]?.value
            val linkText = match.groups[3]?.value
            val linkUrl = match.groups[4]?.value
            when {
                bold != null -> {
                    pushStyle(SpanStyle(fontWeight = FontWeight.Bold, color = textColor))
                    append(bold)
                    pop()
                }
                inlineCode != null -> {
                    pushStyle(
                        SpanStyle(
                            fontFamily = FontFamily.Monospace,
                            fontSize = 13.sp,
                            color = ShkmColors.Secondary,
                            background = Color.White.copy(alpha = 0.07f),
                        )
                    )
                    append(inlineCode)
                    pop()
                }
                linkText != null && linkUrl != null -> {
                    pushStyle(SpanStyle(color = ShkmColors.Secondary, textDecoration = TextDecoration.Underline))
                    append(linkText)
                    pop()
                    if (linkUrl.isNotBlank() && linkUrl != linkText) {
                        append(" (${linkUrl})")
                    }
                }
            }
            cursor = match.range.last + 1
        }
        if (cursor < line.length) append(line.substring(cursor))
        index = cursor
    }
    @Suppress("UNUSED_VARIABLE")
    val unused = index
}

@Composable
private fun CodeBlock(language: String, code: String) {
    val clipboard = LocalClipboardManager.current
    var copied by remember { mutableStateOf(false) }
    LaunchedEffect(copied) {
        if (copied) {
            delay(1500)
            copied = false
        }
    }
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .background(Color(0xFF091117))
            .border(1.dp, Color.White.copy(alpha = 0.09f), RoundedCornerShape(12.dp)),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .background(Color.White.copy(alpha = 0.04f))
                .padding(start = 12.dp, end = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = language.ifBlank { "code" },
                fontSize = 11.sp,
                fontFamily = FontFamily.Monospace,
                color = ShkmColors.OnSurfaceMuted,
                modifier = Modifier.weight(1f),
            )
            IconButton(
                onClick = {
                    clipboard.setText(AnnotatedString(code))
                    copied = true
                },
                modifier = Modifier.size(34.dp),
            ) {
                Icon(
                    imageVector = if (copied) Icons.Outlined.Check else Icons.Outlined.ContentCopy,
                    contentDescription = if (copied) "已复制" else "复制代码",
                    tint = if (copied) ShkmColors.Primary else ShkmColors.OnSurfaceMuted,
                    modifier = Modifier.size(16.dp),
                )
            }
        }
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 12.dp, vertical = 10.dp),
        ) {
            Text(
                text = code,
                fontSize = 12.5.sp,
                lineHeight = 18.sp,
                fontFamily = FontFamily.Monospace,
                color = Color(0xFFD3E3EF),
                softWrap = false,
            )
        }
    }
}

@Composable
fun CodeTextPlaceholder(modifier: Modifier = Modifier) {
    Spacer(modifier = modifier.height(1.dp))
}
