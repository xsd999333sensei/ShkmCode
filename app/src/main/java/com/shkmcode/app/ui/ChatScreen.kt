package com.shkmcode.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.ArrowUpward
import androidx.compose.material.icons.outlined.AutoAwesome
import androidx.compose.material.icons.outlined.Build
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.ContentCopy
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.ExpandMore
import androidx.compose.material.icons.outlined.Lightbulb
import androidx.compose.material.icons.outlined.Menu
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material.icons.outlined.Stop
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.shkmcode.app.core.ChatMessage
import com.shkmcode.app.ui.theme.ShkmColors
import com.shkmcode.app.ui.theme.glass
import kotlinx.coroutines.delay

private val SUGGESTIONS = listOf(
    "列出工作区文件并介绍项目结构",
    "创建一个 hello.py 并运行它",
    "搜索工作区里的 TODO 注释",
)

@Composable
fun ChatScreen(vm: AppViewModel) {
    val conversation = vm.activeConversation
    val messages = conversation?.messages.orEmpty()
    val listState = rememberLazyListState()
    var input by rememberSaveable { mutableStateOf("") }
    var showHistory by remember { mutableStateOf(false) }
    var showModelPicker by remember { mutableStateOf(false) }

    LaunchedEffect(messages.size, vm.streamingText.length) {
        val total = listState.layoutInfo.totalItemsCount
        if (total > 0) listState.scrollToItem(total - 1)
    }

    Column(modifier = Modifier.fillMaxSize()) {
        // 顶部栏（参考 AiCode：菜单 + 会话标题/模型副标题 + 右侧操作）
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = { showHistory = true }) {
                Icon(Icons.Outlined.Menu, contentDescription = "历史对话", tint = ShkmColors.TextPrimary)
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = conversation?.title ?: "新会话",
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                    color = ShkmColors.TextPrimary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Icon(
                        Icons.Outlined.AutoAwesome,
                        contentDescription = null,
                        tint = ShkmColors.Primary,
                        modifier = Modifier.size(13.dp),
                    )
                    Spacer(Modifier.width(4.dp))
                    Text(
                        text = vm.activeProvider.model.ifBlank { "未设置模型" },
                        fontSize = 12.sp,
                        color = ShkmColors.TextSecondary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
            IconButton(onClick = { vm.newConversation() }) {
                Icon(Icons.Outlined.Add, contentDescription = "新对话", tint = ShkmColors.TextPrimary)
            }
            IconButton(onClick = { vm.clearMessages() }, enabled = messages.isNotEmpty() && !vm.running) {
                Icon(
                    Icons.Outlined.DeleteOutline,
                    contentDescription = "清空当前对话",
                    tint = if (messages.isNotEmpty() && !vm.running) ShkmColors.TextPrimary else ShkmColors.Border,
                )
            }
        }

        // 消息列表 / 空状态
        Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
            if (messages.isEmpty() && vm.streamingText.isEmpty() && !vm.running) {
                EmptyState(onSuggestion = { vm.sendMessage(it) })
            } else {
                LazyColumn(
                    state = listState,
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(horizontal = 14.dp, vertical = 10.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    val lastAssistantIndex = messages.indexOfLast { it.role == "assistant" }
                    itemsIndexed(messages, key = { index, _ -> index }) { index, message ->
                        MessageBubble(
                            message = message,
                            isLastAssistant = index == lastAssistantIndex,
                            onRegenerate = { vm.regenerateLast() },
                        )
                    }
                    if (vm.streamingText.isNotEmpty() || vm.running) {
                        item(key = "streaming") {
                            StreamingBubble(text = vm.streamingText, status = vm.statusText)
                        }
                    }
                }
            }
        }

        vm.errorText?.let { error ->
            ErrorCard(message = error, onDismiss = { vm.dismissError() })
        }

        // 底部输入卡片（参考 AiCode：圆角卡片 + 模型胶囊 + 圆形发送按钮）
        val composerShape = RoundedCornerShape(24.dp)
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 8.dp)
                .shadow(10.dp, composerShape, ambientColor = Color(0x141B2430), spotColor = Color(0x141B2430))
                .clip(composerShape)
                .background(Color.White)
                .border(1.dp, ShkmColors.Border, composerShape)
                .padding(start = 6.dp, end = 8.dp, top = 6.dp, bottom = 8.dp),
        ) {
            OutlinedTextField(
                value = input,
                onValueChange = { input = it },
                modifier = Modifier.fillMaxWidth(),
                placeholder = {
                    Text("输入消息与 AI 聊天…", color = ShkmColors.TextSecondary, fontSize = 15.sp)
                },
                maxLines = 6,
                textStyle = MaterialTheme.typography.bodyLarge.copy(fontSize = 15.sp, color = ShkmColors.TextPrimary),
                colors = TextFieldDefaults.colors(
                    focusedContainerColor = Color.Transparent,
                    unfocusedContainerColor = Color.Transparent,
                    disabledContainerColor = Color.Transparent,
                    focusedIndicatorColor = Color.Transparent,
                    unfocusedIndicatorColor = Color.Transparent,
                    disabledIndicatorColor = Color.Transparent,
                    cursorColor = ShkmColors.Primary,
                ),
            )
            Row(
                modifier = Modifier.fillMaxWidth().padding(start = 6.dp, top = 2.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                // 模式标签
                Text(
                    text = "AGENT",
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Bold,
                    color = ShkmColors.Success,
                    modifier = Modifier
                        .clip(RoundedCornerShape(50))
                        .background(ShkmColors.SuccessSoft)
                        .padding(horizontal = 10.dp, vertical = 5.dp),
                )
                Spacer(Modifier.width(8.dp))
                // 模型选择胶囊
                Row(
                    modifier = Modifier
                        .clip(RoundedCornerShape(50))
                        .background(ShkmColors.PrimarySoft)
                        .clickable { showModelPicker = true }
                        .padding(horizontal = 10.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Icon(
                        Icons.Outlined.AutoAwesome,
                        contentDescription = null,
                        tint = ShkmColors.Primary,
                        modifier = Modifier.size(14.dp),
                    )
                    Spacer(Modifier.width(4.dp))
                    Text(
                        text = vm.activeProvider.model.ifBlank { "选择模型" },
                        fontSize = 12.sp,
                        fontWeight = FontWeight.Medium,
                        color = ShkmColors.Primary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                        modifier = Modifier.widthIn(max = 130.dp),
                    )
                    Icon(
                        Icons.Outlined.ExpandMore,
                        contentDescription = "切换模型",
                        tint = ShkmColors.Primary,
                        modifier = Modifier.size(16.dp),
                    )
                }
                Spacer(Modifier.weight(1f))
                val canSend = input.isNotBlank() && !vm.running
                if (vm.running) {
                    IconButton(
                        onClick = { vm.stop() },
                        modifier = Modifier
                            .size(40.dp)
                            .clip(CircleShape)
                            .background(ShkmColors.ErrorSoft),
                    ) {
                        Icon(
                            Icons.Outlined.Stop,
                            contentDescription = "停止",
                            tint = ShkmColors.Error,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                } else {
                    IconButton(
                        onClick = {
                            if (canSend) {
                                vm.sendMessage(input)
                                input = ""
                            }
                        },
                        enabled = canSend,
                        modifier = Modifier
                            .size(40.dp)
                            .clip(CircleShape)
                            .background(if (canSend) ShkmColors.Primary else ShkmColors.Primary.copy(alpha = 0.35f)),
                    ) {
                        Icon(
                            Icons.Outlined.ArrowUpward,
                            contentDescription = "发送",
                            tint = Color.White,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                }
            }
        }
    }

    if (showHistory) {
        HistoryDialog(vm = vm, onDismiss = { showHistory = false })
    }
    if (showModelPicker) {
        ModelPickerDialog(vm = vm, onDismiss = { showModelPicker = false })
    }
}

@Composable
private fun EmptyState(onSuggestion: (String) -> Unit) {
    Column(
        modifier = Modifier.fillMaxSize().padding(horizontal = 28.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Text(
            text = "有什么可以帮你的？",
            fontSize = 26.sp,
            fontWeight = FontWeight.Bold,
            color = ShkmColors.TextPrimary,
        )
        Spacer(Modifier.height(10.dp))
        Text(
            text = "描述你的需求，我来帮你编写、修改或解释代码",
            fontSize = 14.sp,
            color = ShkmColors.TextSecondary,
            textAlign = TextAlign.Center,
        )
        Spacer(Modifier.height(28.dp))
        SUGGESTIONS.forEach { suggestion ->
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 5.dp)
                    .glass(RoundedCornerShape(16.dp))
                    .clickable { onSuggestion(suggestion) }
                    .padding(horizontal = 14.dp, vertical = 12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(
                    Icons.Outlined.Lightbulb,
                    contentDescription = null,
                    tint = ShkmColors.Primary,
                    modifier = Modifier.size(18.dp),
                )
                Spacer(Modifier.width(10.dp))
                Text(text = suggestion, fontSize = 13.5.sp, color = ShkmColors.TextPrimary)
            }
        }
    }
}

@Composable
private fun MessageBubble(
    message: ChatMessage,
    isLastAssistant: Boolean = false,
    onRegenerate: () -> Unit = {},
) {
    when (message.role) {
        "user" -> Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            SelectionContainer {
                Text(
                    text = message.content,
                    fontSize = 15.sp,
                    lineHeight = 22.sp,
                    color = ShkmColors.TextPrimary,
                    modifier = Modifier
                        .widthIn(max = 310.dp)
                        .clip(RoundedCornerShape(20.dp, 20.dp, 6.dp, 20.dp))
                        .background(ShkmColors.PrimarySoft)
                        .padding(horizontal = 14.dp, vertical = 10.dp),
                )
            }
        }

        "assistant" -> Column(modifier = Modifier.fillMaxWidth()) {
            if (message.content.isNotBlank()) {
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .glass(RoundedCornerShape(20.dp, 20.dp, 20.dp, 6.dp))
                        .padding(horizontal = 14.dp, vertical = 12.dp),
                ) {
                    MarkdownContent(
                        text = message.content,
                        textColor = ShkmColors.TextPrimary,
                    )
                }
                MessageActions(message = message, isLastAssistant = isLastAssistant, onRegenerate = onRegenerate)
            }
            if (message.toolCalls.isNotEmpty()) {
                Spacer(Modifier.height(6.dp))
                message.toolCalls.forEach { call ->
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier
                            .padding(vertical = 2.dp)
                            .clip(RoundedCornerShape(50))
                            .background(ShkmColors.PrimarySoft)
                            .padding(horizontal = 9.dp, vertical = 4.dp),
                    ) {
                        Icon(
                            Icons.Outlined.Build,
                            contentDescription = null,
                            tint = ShkmColors.Primary,
                            modifier = Modifier.size(13.dp),
                        )
                        Spacer(Modifier.width(5.dp))
                        Text(
                            text = "调用工具 ${call.name}",
                            fontSize = 11.sp,
                            color = ShkmColors.Primary,
                        )
                    }
                }
            }
        }

        "tool" -> ToolResultCard(message)

        else -> {
            // system 等消息不直接展示
        }
    }
}

@Composable
private fun MessageActions(message: ChatMessage, isLastAssistant: Boolean, onRegenerate: () -> Unit) {
    val clipboard = LocalClipboardManager.current
    var copied by remember { mutableStateOf(false) }
    LaunchedEffect(copied) {
        if (copied) {
            delay(1500)
            copied = false
        }
    }
    Row(
        modifier = Modifier.padding(top = 2.dp, start = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        IconButton(
            onClick = {
                clipboard.setText(AnnotatedString(message.content))
                copied = true
            },
            modifier = Modifier.size(30.dp),
        ) {
            Icon(
                imageVector = if (copied) Icons.Outlined.Check else Icons.Outlined.ContentCopy,
                contentDescription = if (copied) "已复制" else "复制回复",
                tint = if (copied) ShkmColors.Success else ShkmColors.TextSecondary,
                modifier = Modifier.size(15.dp),
            )
        }
        if (isLastAssistant) {
            IconButton(onClick = onRegenerate, modifier = Modifier.size(30.dp)) {
                Icon(
                    Icons.Outlined.Refresh,
                    contentDescription = "重新生成",
                    tint = ShkmColors.TextSecondary,
                    modifier = Modifier.size(15.dp),
                )
            }
        }
    }
}

@Composable
private fun ToolResultCard(message: ChatMessage) {
    var expanded by remember { mutableStateOf(false) }
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(ShkmColors.SurfaceVariant)
            .border(1.dp, ShkmColors.Border, RoundedCornerShape(14.dp))
            .clickable { expanded = !expanded }
            .padding(horizontal = 12.dp, vertical = 9.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = "工具结果 · ${message.name ?: "tool"}",
                fontSize = 11.sp,
                fontWeight = FontWeight.Medium,
                color = ShkmColors.Primary,
                modifier = Modifier.weight(1f),
            )
            Text(
                text = if (expanded) "收起" else "展开",
                fontSize = 11.sp,
                color = ShkmColors.TextSecondary,
            )
        }
        Spacer(Modifier.height(4.dp))
        SelectionContainer {
            Text(
                text = message.content,
                fontSize = 12.sp,
                fontFamily = FontFamily.Monospace,
                lineHeight = 17.sp,
                color = ShkmColors.CodeText,
                maxLines = if (expanded) Int.MAX_VALUE else 6,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

@Composable
private fun StreamingBubble(text: String, status: String) {
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .glass(RoundedCornerShape(20.dp, 20.dp, 20.dp, 6.dp))
            .padding(horizontal = 14.dp, vertical = 12.dp),
    ) {
        if (text.isNotEmpty()) {
            Text(
                text = "$text▌",
                fontSize = 15.sp,
                lineHeight = 22.sp,
                color = ShkmColors.TextPrimary,
            )
        }
        if (status.isNotEmpty()) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(modifier = Modifier.size(12.dp), strokeWidth = 1.5.dp, color = ShkmColors.Primary)
                Spacer(Modifier.width(6.dp))
                Text(text = status, fontSize = 12.sp, color = ShkmColors.Primary)
            }
        }
        if (text.isEmpty() && status.isEmpty()) {
            Text(text = "思考中…", fontSize = 14.sp, color = ShkmColors.TextSecondary)
        }
    }
}

@Composable
private fun ErrorCard(message: String, onDismiss: () -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 4.dp)
            .clip(RoundedCornerShape(14.dp))
            .background(ShkmColors.ErrorSoft)
            .border(1.dp, ShkmColors.Error.copy(alpha = 0.25f), RoundedCornerShape(14.dp))
            .padding(start = 12.dp, top = 8.dp, bottom = 8.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = message,
            fontSize = 12.sp,
            color = ShkmColors.Error,
            modifier = Modifier.weight(1f),
            maxLines = 4,
            overflow = TextOverflow.Ellipsis,
        )
        IconButton(onClick = onDismiss) {
            Icon(Icons.Outlined.Close, contentDescription = "关闭", tint = ShkmColors.Error, modifier = Modifier.size(16.dp))
        }
    }
}

@Composable
private fun HistoryDialog(vm: AppViewModel, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = ShkmColors.Surface,
        title = { Text("历史对话", color = ShkmColors.TextPrimary, fontWeight = FontWeight.Bold) },
        text = {
            Column(
                modifier = Modifier
                    .heightIn(max = 420.dp)
                    .verticalScroll(rememberScrollState()),
            ) {
                if (vm.conversations.isEmpty()) {
                    Text("暂无对话", color = ShkmColors.TextSecondary)
                }
                vm.conversations.forEach { conv ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 2.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(
                                if (conv.id == vm.activeConversationId) ShkmColors.PrimarySoft else Color.Transparent
                            )
                            .clickable {
                                vm.selectConversation(conv.id)
                                onDismiss()
                            }
                            .padding(horizontal = 10.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = conv.title,
                                fontSize = 14.sp,
                                color = ShkmColors.TextPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = "${conv.messages.size} 条消息",
                                fontSize = 11.sp,
                                color = ShkmColors.TextSecondary,
                            )
                        }
                        IconButton(onClick = {
                            vm.deleteConversation(conv.id)
                            if (vm.conversations.isEmpty()) onDismiss()
                        }) {
                            Icon(
                                Icons.Outlined.DeleteOutline,
                                contentDescription = "删除对话",
                                tint = ShkmColors.TextSecondary,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = {
                vm.newConversation()
                onDismiss()
            }) {
                Text("新建对话", color = ShkmColors.Primary)
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text("关闭", color = ShkmColors.TextSecondary)
            }
        },
    )
}

@Composable
private fun ModelPickerDialog(vm: AppViewModel, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = ShkmColors.Surface,
        title = { Text("选择模型", color = ShkmColors.TextPrimary, fontWeight = FontWeight.Bold) },
        text = {
            Column(modifier = Modifier.heightIn(max = 420.dp).verticalScroll(rememberScrollState())) {
                vm.settings.providers.forEach { provider ->
                    val selected = provider.id == vm.settings.activeProviderId
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(vertical = 2.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(if (selected) ShkmColors.PrimarySoft else Color.Transparent)
                            .clickable {
                                vm.setActiveProvider(provider.id)
                                onDismiss()
                            }
                            .padding(horizontal = 10.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            modifier = Modifier
                                .size(34.dp)
                                .clip(RoundedCornerShape(10.dp))
                                .background(if (selected) ShkmColors.Primary.copy(alpha = 0.16f) else ShkmColors.SurfaceVariant),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                Icons.Outlined.AutoAwesome,
                                contentDescription = null,
                                tint = if (selected) ShkmColors.Primary else ShkmColors.TextSecondary,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                        Spacer(Modifier.width(10.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = provider.model.ifBlank { "未设置模型" },
                                fontSize = 14.sp,
                                fontWeight = FontWeight.Medium,
                                color = if (provider.model.isBlank()) ShkmColors.Error else ShkmColors.TextPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = provider.name,
                                fontSize = 11.sp,
                                color = ShkmColors.TextSecondary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) { Text("关闭", color = ShkmColors.Primary) }
        },
    )
}
