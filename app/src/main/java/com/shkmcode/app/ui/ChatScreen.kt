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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.Build
import androidx.compose.material.icons.outlined.Close
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.List
import androidx.compose.material.icons.outlined.Send
import androidx.compose.material.icons.outlined.Stop
import androidx.compose.material3.AlertDialog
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.shkmcode.app.core.ChatMessage
import com.shkmcode.app.ui.theme.ShkmColors
import com.shkmcode.app.ui.theme.glass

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

    LaunchedEffect(messages.size, vm.streamingText.length) {
        val total = listState.layoutInfo.totalItemsCount
        if (total > 0) listState.scrollToItem(total - 1)
    }

    Column(modifier = Modifier.fillMaxSize()) {
        // 顶部栏
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = conversation?.title ?: "ShkmCode",
                    style = MaterialTheme.typography.titleMedium,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = "${vm.activeProvider.name} · ${vm.activeProvider.model.ifBlank { "未设置模型" }}",
                    style = MaterialTheme.typography.labelSmall,
                    color = ShkmColors.OnSurfaceMuted,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            IconButton(onClick = { showHistory = true }) {
                Icon(Icons.Outlined.List, contentDescription = "历史对话", tint = ShkmColors.OnSurfaceMuted)
            }
            IconButton(onClick = { vm.newConversation() }) {
                Icon(Icons.Outlined.Add, contentDescription = "新对话", tint = ShkmColors.Primary)
            }
            IconButton(onClick = { vm.clearMessages() }, enabled = messages.isNotEmpty() && !vm.running) {
                Icon(
                    Icons.Outlined.DeleteOutline,
                    contentDescription = "清空当前对话",
                    tint = if (messages.isNotEmpty() && !vm.running) ShkmColors.OnSurfaceMuted else Color(0x44FFFFFF),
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
                    itemsIndexed(messages, key = { index, _ -> index }) { _, message ->
                        MessageBubble(message)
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

        // 输入栏
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.Bottom,
        ) {
            OutlinedTextField(
                value = input,
                onValueChange = { input = it },
                modifier = Modifier.weight(1f),
                placeholder = { Text("描述任务，ShkmCode 会读写工作区并执行命令…", color = ShkmColors.OnSurfaceMuted, fontSize = 13.sp) },
                shape = RoundedCornerShape(22.dp),
                maxLines = 5,
                colors = TextFieldDefaults.colors(
                    focusedContainerColor = ShkmColors.GlassFill,
                    unfocusedContainerColor = ShkmColors.GlassFill,
                    disabledContainerColor = ShkmColors.GlassFill,
                    focusedIndicatorColor = Color.Transparent,
                    unfocusedIndicatorColor = Color.Transparent,
                    disabledIndicatorColor = Color.Transparent,
                    cursorColor = ShkmColors.Primary,
                    focusedTextColor = Color(0xFFE8F1F7),
                    unfocusedTextColor = Color(0xFFE8F1F7),
                ),
            )
            Spacer(Modifier.width(8.dp))
            val canSend = input.isNotBlank() && !vm.running
            IconButton(
                onClick = {
                    if (vm.running) {
                        vm.stop()
                    } else if (canSend) {
                        vm.sendMessage(input)
                        input = ""
                    }
                },
                modifier = Modifier
                    .size(48.dp)
                    .clip(RoundedCornerShape(24.dp))
                    .background(if (vm.running) ShkmColors.Error.copy(alpha = 0.22f) else ShkmColors.Primary.copy(alpha = if (canSend) 0.22f else 0.07f)),
            ) {
                Icon(
                    imageVector = if (vm.running) Icons.Outlined.Stop else Icons.Outlined.Send,
                    contentDescription = if (vm.running) "停止" else "发送",
                    tint = if (vm.running) ShkmColors.Error else if (canSend) ShkmColors.Primary else ShkmColors.OnSurfaceMuted,
                )
            }
        }
    }

    if (showHistory) {
        HistoryDialog(vm = vm, onDismiss = { showHistory = false })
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
            text = "ShkmCode",
            style = MaterialTheme.typography.headlineMedium,
            color = ShkmColors.Primary,
        )
        Spacer(Modifier.height(8.dp))
        Text(
            text = "口袋里的 AI 编程助手\n读写文件 · 搜索代码 · 执行命令",
            style = MaterialTheme.typography.bodyMedium,
            color = ShkmColors.OnSurfaceMuted,
            textAlign = androidx.compose.ui.text.style.TextAlign.Center,
        )
        Spacer(Modifier.height(26.dp))
        SUGGESTIONS.forEach { suggestion ->
            Text(
                text = suggestion,
                fontSize = 13.sp,
                color = Color(0xFFD7E6F0),
                modifier = Modifier
                    .padding(vertical = 5.dp)
                    .clip(RoundedCornerShape(16.dp))
                    .glass(RoundedCornerShape(16.dp))
                    .clickable { onSuggestion(suggestion) }
                    .padding(horizontal = 16.dp, vertical = 10.dp),
            )
        }
    }
}

@Composable
private fun MessageBubble(message: ChatMessage) {
    when (message.role) {
        "user" -> Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
            SelectionContainer {
                Text(
                    text = message.content,
                    fontSize = 15.sp,
                    color = Color(0xFFF0F7FB),
                    modifier = Modifier
                        .widthIn(max = 310.dp)
                        .clip(RoundedCornerShape(18.dp, 18.dp, 4.dp, 18.dp))
                        .background(ShkmColors.Primary.copy(alpha = 0.17f))
                        .border(1.dp, ShkmColors.Primary.copy(alpha = 0.28f), RoundedCornerShape(18.dp, 18.dp, 4.dp, 18.dp))
                        .padding(horizontal = 13.dp, vertical = 9.dp),
                )
            }
        }

        "assistant" -> Column(modifier = Modifier.fillMaxWidth()) {
            if (message.content.isNotBlank()) {
                SelectionContainer {
                    Text(
                        text = message.content,
                        fontSize = 15.sp,
                        lineHeight = 22.sp,
                        color = Color(0xFFE8F1F7),
                        modifier = Modifier
                            .fillMaxWidth()
                            .glass(RoundedCornerShape(18.dp, 18.dp, 18.dp, 4.dp))
                            .padding(horizontal = 13.dp, vertical = 10.dp),
                    )
                }
            }
            if (message.toolCalls.isNotEmpty()) {
                Spacer(Modifier.height(6.dp))
                message.toolCalls.forEach { call ->
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        modifier = Modifier
                            .padding(vertical = 2.dp)
                            .clip(RoundedCornerShape(10.dp))
                            .background(Color.White.copy(alpha = 0.05f))
                            .padding(horizontal = 8.dp, vertical = 4.dp),
                    ) {
                        Icon(
                            Icons.Outlined.Build,
                            contentDescription = null,
                            tint = ShkmColors.Secondary,
                            modifier = Modifier.size(13.dp),
                        )
                        Spacer(Modifier.width(5.dp))
                        Text(
                            text = "调用工具 ${call.name}",
                            fontSize = 11.sp,
                            color = ShkmColors.OnSurfaceMuted,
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
private fun ToolResultCard(message: ChatMessage) {
    var expanded by remember { mutableStateOf(false) }
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(14.dp))
            .background(Color(0x14000000))
            .border(1.dp, Color.White.copy(alpha = 0.08f), RoundedCornerShape(14.dp))
            .clickable { expanded = !expanded }
            .padding(horizontal = 11.dp, vertical = 8.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                text = "工具结果 · ${message.name ?: "tool"}",
                fontSize = 11.sp,
                color = ShkmColors.Secondary,
                modifier = Modifier.weight(1f),
            )
            Text(
                text = if (expanded) "收起" else "展开",
                fontSize = 11.sp,
                color = ShkmColors.OnSurfaceMuted,
            )
        }
        Spacer(Modifier.height(4.dp))
        SelectionContainer {
            Text(
                text = message.content,
                fontSize = 12.sp,
                fontFamily = FontFamily.Monospace,
                lineHeight = 17.sp,
                color = Color(0xFFBECFDB),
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
            .glass(RoundedCornerShape(18.dp, 18.dp, 18.dp, 4.dp))
            .padding(horizontal = 13.dp, vertical = 10.dp),
    ) {
        if (text.isNotEmpty()) {
            Text(
                text = "$text▌",
                fontSize = 15.sp,
                lineHeight = 22.sp,
                color = Color(0xFFE8F1F7),
            )
        }
        if (status.isNotEmpty()) {
            Text(
                text = status,
                fontSize = 12.sp,
                color = ShkmColors.Secondary,
            )
        }
        if (text.isEmpty() && status.isEmpty()) {
            Text(text = "思考中…", fontSize = 14.sp, color = ShkmColors.OnSurfaceMuted)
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
            .background(ShkmColors.Error.copy(alpha = 0.12f))
            .border(1.dp, ShkmColors.Error.copy(alpha = 0.35f), RoundedCornerShape(14.dp))
            .padding(start = 12.dp, top = 8.dp, bottom = 8.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            text = message,
            fontSize = 12.sp,
            color = Color(0xFFFFC2CA),
            modifier = Modifier.weight(1f),
            maxLines = 4,
            overflow = TextOverflow.Ellipsis,
        )
        IconButton(onClick = onDismiss) {
            Icon(Icons.Outlined.Close, contentDescription = "关闭", tint = Color(0xFFFFC2CA), modifier = Modifier.size(16.dp))
        }
    }
}

@Composable
private fun HistoryDialog(vm: AppViewModel, onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        containerColor = ShkmColors.Surface,
        title = { Text("历史对话") },
        text = {
            Column(
                modifier = Modifier
                    .heightIn(max = 420.dp)
                    .verticalScroll(rememberScrollState()),
            ) {
                if (vm.conversations.isEmpty()) {
                    Text("暂无对话", color = ShkmColors.OnSurfaceMuted)
                }
                vm.conversations.forEach { conv ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(12.dp))
                            .background(
                                if (conv.id == vm.activeConversationId) ShkmColors.Primary.copy(alpha = 0.12f)
                                else Color.Transparent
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
                                color = Color(0xFFE8F1F7),
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = "${conv.messages.size} 条消息",
                                fontSize = 11.sp,
                                color = ShkmColors.OnSurfaceMuted,
                            )
                        }
                        IconButton(onClick = {
                            vm.deleteConversation(conv.id)
                            if (vm.conversations.isEmpty()) onDismiss()
                        }) {
                            Icon(Icons.Outlined.DeleteOutline, contentDescription = "删除对话", tint = ShkmColors.OnSurfaceMuted, modifier = Modifier.size(18.dp))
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
                Text("关闭", color = ShkmColors.OnSurfaceMuted)
            }
        },
    )
}
