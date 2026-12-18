package com.shkmcode.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.RadioButtonDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import com.shkmcode.app.BuildConfig
import com.shkmcode.app.core.DEFAULT_SYSTEM_PROMPT
import com.shkmcode.app.core.ProviderConfig
import com.shkmcode.app.ui.theme.ShkmColors
import com.shkmcode.app.ui.theme.glass

@Composable
fun SettingsScreen(vm: AppViewModel) {
    var editingProvider by remember { mutableStateOf<ProviderConfig?>(null) }
    var promptDraft by remember(vm.settings.systemPrompt) { mutableStateOf(vm.settings.systemPrompt) }
    var workspaceDraft by remember(vm.settings.workspacePath) { mutableStateOf(vm.settings.workspacePath) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Text("设置", style = MaterialTheme.typography.titleLarge)

        // ---------- 服务商 ----------
        SectionTitle("服务商与模型")
        vm.settings.providers.forEach { provider ->
            val selected = provider.id == vm.settings.activeProviderId
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .glass(RoundedCornerShape(16.dp))
                    .padding(horizontal = 6.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                RadioButton(
                    selected = selected,
                    onClick = { vm.setActiveProvider(provider.id) },
                    colors = RadioButtonDefaults.colors(
                        selectedColor = ShkmColors.Primary,
                        unselectedColor = ShkmColors.OnSurfaceMuted,
                    ),
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(provider.name, fontSize = 14.sp, color = Color(0xFFE8F1F7), maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(
                        text = provider.model.ifBlank { "未设置模型" },
                        fontSize = 12.sp,
                        color = if (provider.model.isBlank()) ShkmColors.Error else ShkmColors.Primary,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = provider.baseUrl,
                        fontSize = 11.sp,
                        color = ShkmColors.OnSurfaceMuted,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(onClick = { editingProvider = provider }) {
                    Icon(Icons.Outlined.Edit, contentDescription = "编辑", tint = ShkmColors.OnSurfaceMuted, modifier = Modifier.size(18.dp))
                }
                if (vm.settings.providers.size > 1) {
                    IconButton(onClick = { vm.deleteProvider(provider.id) }) {
                        Icon(Icons.Outlined.DeleteOutline, contentDescription = "删除", tint = ShkmColors.OnSurfaceMuted, modifier = Modifier.size(18.dp))
                    }
                }
            }
        }
        OutlinedButton(
            onClick = {
                editingProvider = ProviderConfig(
                    id = "custom_" + System.currentTimeMillis().toString(36),
                    name = "自定义服务商",
                    baseUrl = "https://api.example.com/v1",
                    model = "",
                )
            },
            shape = RoundedCornerShape(14.dp),
        ) {
            Icon(Icons.Outlined.Add, contentDescription = null, tint = ShkmColors.Primary, modifier = Modifier.size(18.dp))
            Spacer(Modifier.width(6.dp))
            Text("添加服务商", color = ShkmColors.Primary)
        }
        Text(
            text = "支持任何 OpenAI 兼容的 /chat/completions 接口；API Key 仅保存在本机应用私有目录。",
            fontSize = 11.sp,
            color = ShkmColors.OnSurfaceMuted,
        )

        // ---------- Agent ----------
        SectionTitle("Agent")
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glass(RoundedCornerShape(16.dp))
                .padding(12.dp),
        ) {
            Text("系统提示词", fontSize = 13.sp, color = Color(0xFFE8F1F7))
            Spacer(Modifier.height(6.dp))
            OutlinedTextField(
                value = promptDraft,
                onValueChange = { promptDraft = it },
                modifier = Modifier.fillMaxWidth(),
                textStyle = MaterialTheme.typography.bodySmall.copy(lineHeight = 18.sp),
                colors = settingFieldColors(),
            )
            Spacer(Modifier.height(6.dp))
            Row(horizontalArrangement = Arrangement.End, modifier = Modifier.fillMaxWidth()) {
                TextButton(onClick = { promptDraft = DEFAULT_SYSTEM_PROMPT }) {
                    Text("恢复默认", color = ShkmColors.OnSurfaceMuted)
                }
                TextButton(onClick = { vm.updateSystemPrompt(promptDraft) }) {
                    Text("保存", color = ShkmColors.Primary)
                }
            }
            Spacer(Modifier.height(4.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text("单次任务最大步数", fontSize = 13.sp, color = Color(0xFFE8F1F7), modifier = Modifier.weight(1f))
                TextButton(onClick = { vm.updateMaxSteps(vm.settings.maxAgentSteps - 2) }) {
                    Text("−", color = ShkmColors.Primary, fontSize = 18.sp)
                }
                Text("${vm.settings.maxAgentSteps}", fontSize = 14.sp, color = ShkmColors.Primary, fontFamily = FontFamily.Monospace)
                TextButton(onClick = { vm.updateMaxSteps(vm.settings.maxAgentSteps + 2) }) {
                    Text("+", color = ShkmColors.Primary, fontSize = 18.sp)
                }
            }
        }

        // ---------- 工作区 ----------
        SectionTitle("工作区")
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glass(RoundedCornerShape(16.dp))
                .padding(12.dp),
        ) {
            Text("工作区路径", fontSize = 13.sp, color = Color(0xFFE8F1F7))
            Spacer(Modifier.height(6.dp))
            OutlinedTextField(
                value = workspaceDraft,
                onValueChange = { workspaceDraft = it },
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                textStyle = MaterialTheme.typography.bodySmall.copy(fontFamily = FontFamily.Monospace),
                colors = settingFieldColors(),
            )
            Spacer(Modifier.height(6.dp))
            Row(horizontalArrangement = Arrangement.End, modifier = Modifier.fillMaxWidth()) {
                TextButton(onClick = { workspaceDraft = vm.workspaceDir().absolutePath }) {
                    Text("当前路径", color = ShkmColors.OnSurfaceMuted)
                }
                TextButton(onClick = { vm.updateWorkspacePath(workspaceDraft) }) {
                    Text("应用", color = ShkmColors.Primary)
                }
            }
            Text(
                text = "当前：${vm.settings.workspacePath}",
                fontSize = 11.sp,
                fontFamily = FontFamily.Monospace,
                color = ShkmColors.OnSurfaceMuted,
            )
        }

        // ---------- 关于 ----------
        SectionTitle("关于")
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glass(RoundedCornerShape(16.dp))
                .padding(12.dp),
        ) {
            Text("ShkmCode v${BuildConfig.VERSION_NAME}", fontSize = 14.sp, color = ShkmColors.Primary)
            Spacer(Modifier.height(4.dp))
            Text(
                text = "运行在 Android 上的 AI 编程助手。v0.2 已实现：多服务商 OpenAI 兼容流式对话、Agent 工具循环（文件读写/搜索/命令执行）、Markdown 与代码块渲染、内置命令终端、AGENTS.md 项目约定注入、上下文预算裁剪、工作区文件管理与设置持久化。",
                fontSize = 12.sp,
                lineHeight = 18.sp,
                color = ShkmColors.OnSurfaceMuted,
            )
        }
        Spacer(Modifier.height(16.dp))
    }

    editingProvider?.let { provider ->
        ProviderEditorDialog(
            initial = provider,
            isNew = vm.settings.providers.none { it.id == provider.id },
            onDismiss = { editingProvider = null },
            onSave = {
                vm.updateProvider(it)
                editingProvider = null
            },
        )
    }
}

@Composable
private fun SectionTitle(text: String) {
    Text(
        text = text,
        fontSize = 13.sp,
        color = ShkmColors.Secondary,
        modifier = Modifier.padding(top = 8.dp, start = 2.dp),
    )
}

@Composable
private fun ProviderEditorDialog(
    initial: ProviderConfig,
    isNew: Boolean,
    onDismiss: () -> Unit,
    onSave: (ProviderConfig) -> Unit,
) {
    var name by remember { mutableStateOf(initial.name) }
    var baseUrl by remember { mutableStateOf(initial.baseUrl) }
    var apiKey by remember { mutableStateOf(initial.apiKey) }
    var model by remember { mutableStateOf(initial.model) }
    var temperature by remember { mutableStateOf(initial.temperature.toString()) }

    Dialog(onDismissRequest = onDismiss) {
        Surface(
            shape = RoundedCornerShape(20.dp),
            color = ShkmColors.Surface,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(modifier = Modifier.padding(16.dp).verticalScroll(rememberScrollState())) {
                Text(if (isNew) "添加服务商" else "编辑服务商", style = MaterialTheme.typography.titleMedium)
                Spacer(Modifier.height(10.dp))
                DialogField("名称", name) { name = it }
                DialogField("Base URL（OpenAI 兼容，通常以 /v1 结尾）", baseUrl, mono = true) { baseUrl = it }
                DialogField("API Key", apiKey, password = true) { apiKey = it }
                DialogField("模型名称", model) { model = it }
                DialogField("温度（0~2）", temperature, keyboardType = KeyboardType.Decimal) { temperature = it }
                Spacer(Modifier.height(10.dp))
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                    TextButton(onClick = onDismiss) { Text("取消", color = ShkmColors.OnSurfaceMuted) }
                    Spacer(Modifier.width(6.dp))
                    TextButton(onClick = {
                        onSave(
                            initial.copy(
                                name = name.trim().ifBlank { "未命名" },
                                baseUrl = baseUrl.trim(),
                                apiKey = apiKey.trim(),
                                model = model.trim(),
                                temperature = (temperature.toDoubleOrNull() ?: 0.2).coerceIn(0.0, 2.0),
                            )
                        )
                    }) { Text("保存", color = ShkmColors.Primary) }
                }
            }
        }
    }
}

@Composable
private fun DialogField(
    label: String,
    value: String,
    mono: Boolean = false,
    password: Boolean = false,
    keyboardType: KeyboardType = KeyboardType.Text,
    onValueChange: (String) -> Unit,
) {
    OutlinedTextField(
        value = value,
        onValueChange = onValueChange,
        modifier = Modifier.fillMaxWidth().padding(bottom = 8.dp),
        label = { Text(label, fontSize = 12.sp) },
        singleLine = true,
        textStyle = MaterialTheme.typography.bodyMedium.copy(
            fontFamily = if (mono) FontFamily.Monospace else FontFamily.Default,
        ),
        visualTransformation = if (password) PasswordVisualTransformation() else androidx.compose.ui.text.input.VisualTransformation.None,
        keyboardOptions = KeyboardOptions(keyboardType = if (password) KeyboardType.Password else keyboardType),
        colors = settingFieldColors(),
    )
}

@Composable
private fun settingFieldColors() = TextFieldDefaults.colors(
    focusedContainerColor = Color.White.copy(alpha = 0.05f),
    unfocusedContainerColor = Color.White.copy(alpha = 0.05f),
    focusedIndicatorColor = ShkmColors.Primary.copy(alpha = 0.6f),
    unfocusedIndicatorColor = Color.White.copy(alpha = 0.15f),
    cursorColor = ShkmColors.Primary,
    focusedTextColor = Color(0xFFE8F1F7),
    unfocusedTextColor = Color(0xFFE8F1F7),
    focusedLabelColor = ShkmColors.OnSurfaceMuted,
    unfocusedLabelColor = ShkmColors.OnSurfaceMuted,
)
