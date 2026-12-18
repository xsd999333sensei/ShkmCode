package com.shkmcode.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.Add
import androidx.compose.material.icons.outlined.AutoAwesome
import androidx.compose.material.icons.outlined.Check
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.Edit
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import com.shkmcode.app.BuildConfig
import com.shkmcode.app.core.DEFAULT_SYSTEM_PROMPT
import com.shkmcode.app.core.ProviderConfig
import com.shkmcode.app.ui.theme.ShkmColors
import com.shkmcode.app.ui.theme.glass
import kotlinx.coroutines.launch

@Composable
fun SettingsScreen(vm: AppViewModel) {
    var editingProvider by remember { mutableStateOf<ProviderConfig?>(null) }
    var promptDraft by remember(vm.settings.systemPrompt) { mutableStateOf(vm.settings.systemPrompt) }
    var workspaceDraft by remember(vm.settings.workspacePath) { mutableStateOf(vm.settings.workspacePath) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 16.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = "设置",
                fontSize = 20.sp,
                fontWeight = FontWeight.Bold,
                color = ShkmColors.TextPrimary,
                modifier = Modifier.weight(1f),
            )
            Row(
                modifier = Modifier
                    .clip(RoundedCornerShape(50))
                    .background(ShkmColors.PrimarySoft)
                    .clickable {
                        editingProvider = ProviderConfig(
                            id = "custom_" + System.currentTimeMillis().toString(36),
                            name = "自定义服务商",
                            baseUrl = "https://api.example.com/v1",
                            model = "",
                        )
                    }
                    .padding(horizontal = 12.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Icon(Icons.Outlined.Add, contentDescription = null, tint = ShkmColors.Primary, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(4.dp))
                Text("添加服务商", fontSize = 12.sp, fontWeight = FontWeight.Medium, color = ShkmColors.Primary)
            }
        }

        // ---------- 服务商 ----------
        SectionTitle("服务商与模型")
        Column(
            modifier = Modifier.fillMaxWidth().glass(RoundedCornerShape(20.dp)),
        ) {
            vm.settings.providers.forEachIndexed { index, provider ->
                val selected = provider.id == vm.settings.activeProviderId
                if (index > 0) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .height(1.dp)
                            .background(ShkmColors.Border),
                    )
                }
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable { vm.setActiveProvider(provider.id) }
                        .padding(start = 14.dp, top = 12.dp, bottom = 12.dp, end = 4.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Box(
                        modifier = Modifier
                            .size(42.dp)
                            .clip(RoundedCornerShape(12.dp))
                            .background(if (selected) ShkmColors.PrimarySoft else ShkmColors.SurfaceVariant),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            Icons.Outlined.AutoAwesome,
                            contentDescription = null,
                            tint = if (selected) ShkmColors.Primary else ShkmColors.TextSecondary,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                    Spacer(Modifier.width(12.dp))
                    Column(modifier = Modifier.weight(1f)) {
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                text = provider.name,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = ShkmColors.TextPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                                modifier = Modifier.weight(1f, fill = false),
                            )
                            if (selected) {
                                Spacer(Modifier.width(6.dp))
                                Text(
                                    text = "当前",
                                    fontSize = 10.5.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = ShkmColors.Success,
                                    modifier = Modifier
                                        .clip(RoundedCornerShape(50))
                                        .background(ShkmColors.SuccessSoft)
                                        .padding(horizontal = 7.dp, vertical = 2.dp),
                                )
                            }
                        }
                        Spacer(Modifier.height(3.dp))
                        Text(
                            text = provider.model.ifBlank { "未设置模型" },
                            fontSize = 12.sp,
                            color = if (provider.model.isBlank()) ShkmColors.Error else ShkmColors.TextSecondary,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = provider.baseUrl,
                            fontSize = 11.sp,
                            color = ShkmColors.TextSecondary.copy(alpha = 0.75f),
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    if (selected) {
                        Icon(
                            Icons.Outlined.Check,
                            contentDescription = "当前服务商",
                            tint = ShkmColors.Primary,
                            modifier = Modifier.size(20.dp),
                        )
                        Spacer(Modifier.width(4.dp))
                    }
                    IconButton(onClick = { editingProvider = provider }) {
                        Icon(
                            Icons.Outlined.Edit,
                            contentDescription = "编辑",
                            tint = ShkmColors.TextSecondary,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                    if (vm.settings.providers.size > 1) {
                        IconButton(onClick = { vm.deleteProvider(provider.id) }) {
                            Icon(
                                Icons.Outlined.DeleteOutline,
                                contentDescription = "删除",
                                tint = ShkmColors.TextSecondary,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    } else {
                        Spacer(Modifier.width(8.dp))
                    }
                }
            }
        }
        Text(
            text = "支持任何 OpenAI 兼容的 /chat/completions 接口；API Key 仅保存在本机应用私有目录。",
            fontSize = 11.sp,
            color = ShkmColors.TextSecondary,
            modifier = Modifier.padding(horizontal = 4.dp),
        )

        // ---------- Agent ----------
        SectionTitle("Agent")
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glass(RoundedCornerShape(20.dp))
                .padding(14.dp),
        ) {
            Text("系统提示词", fontSize = 13.sp, fontWeight = FontWeight.Medium, color = ShkmColors.TextPrimary)
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(
                value = promptDraft,
                onValueChange = { promptDraft = it },
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(14.dp),
                textStyle = MaterialTheme.typography.bodySmall.copy(lineHeight = 18.sp, color = ShkmColors.TextPrimary),
                colors = settingFieldColors(),
            )
            Row(horizontalArrangement = Arrangement.End, modifier = Modifier.fillMaxWidth()) {
                TextButton(onClick = { promptDraft = DEFAULT_SYSTEM_PROMPT }) {
                    Text("恢复默认", color = ShkmColors.TextSecondary)
                }
                TextButton(onClick = { vm.updateSystemPrompt(promptDraft) }) {
                    Text("保存", color = ShkmColors.Primary)
                }
            }
            Box(modifier = Modifier.fillMaxWidth().height(1.dp).background(ShkmColors.Border))
            Spacer(Modifier.height(8.dp))
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    text = "单次任务最大步数",
                    fontSize = 13.sp,
                    color = ShkmColors.TextPrimary,
                    modifier = Modifier.weight(1f),
                )
                StepButton("−") { vm.updateMaxSteps(vm.settings.maxAgentSteps - 2) }
                Text(
                    text = "${vm.settings.maxAgentSteps}",
                    fontSize = 14.sp,
                    fontWeight = FontWeight.SemiBold,
                    color = ShkmColors.Primary,
                    fontFamily = FontFamily.Monospace,
                    modifier = Modifier.padding(horizontal = 10.dp),
                )
                StepButton("+") { vm.updateMaxSteps(vm.settings.maxAgentSteps + 2) }
            }
        }

        // ---------- 工作区 ----------
        SectionTitle("工作区")
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glass(RoundedCornerShape(20.dp))
                .padding(14.dp),
        ) {
            Text("工作区路径", fontSize = 13.sp, fontWeight = FontWeight.Medium, color = ShkmColors.TextPrimary)
            Spacer(Modifier.height(8.dp))
            OutlinedTextField(
                value = workspaceDraft,
                onValueChange = { workspaceDraft = it },
                modifier = Modifier.fillMaxWidth(),
                singleLine = true,
                shape = RoundedCornerShape(14.dp),
                textStyle = MaterialTheme.typography.bodySmall.copy(
                    fontFamily = FontFamily.Monospace,
                    color = ShkmColors.TextPrimary,
                ),
                colors = settingFieldColors(),
            )
            Row(horizontalArrangement = Arrangement.End, modifier = Modifier.fillMaxWidth()) {
                TextButton(onClick = { workspaceDraft = vm.workspaceDir().absolutePath }) {
                    Text("当前路径", color = ShkmColors.TextSecondary)
                }
                TextButton(onClick = { vm.updateWorkspacePath(workspaceDraft) }) {
                    Text("应用", color = ShkmColors.Primary)
                }
            }
            Text(
                text = "当前：${vm.settings.workspacePath}",
                fontSize = 11.sp,
                fontFamily = FontFamily.Monospace,
                color = ShkmColors.TextSecondary,
            )
        }

        // ---------- 关于 ----------
        SectionTitle("关于")
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .glass(RoundedCornerShape(20.dp))
                .padding(14.dp),
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(
                    modifier = Modifier
                        .size(38.dp)
                        .clip(RoundedCornerShape(11.dp))
                        .background(ShkmColors.PrimarySoft),
                    contentAlignment = Alignment.Center,
                ) {
                    Text("S", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = ShkmColors.Primary)
                }
                Spacer(Modifier.width(10.dp))
                Column {
                    Text("ShkmCode v${BuildConfig.VERSION_NAME}", fontSize = 14.sp, fontWeight = FontWeight.SemiBold, color = ShkmColors.TextPrimary)
                    Text("Android AI 编程助手", fontSize = 11.sp, color = ShkmColors.TextSecondary)
                }
            }
            Spacer(Modifier.height(8.dp))
            Text(
                text = "多服务商流式对话、Agent 工具循环（文件读写/搜索/命令执行）、Markdown 与代码块渲染、内置终端、AGENTS.md 项目约定注入、上下文裁剪与工作区文件管理。",
                fontSize = 12.sp,
                lineHeight = 18.sp,
                color = ShkmColors.TextSecondary,
            )
        }
        Spacer(Modifier.height(12.dp))
    }

    editingProvider?.let { provider ->
        ProviderEditorDialog(
            initial = provider,
            isNew = vm.settings.providers.none { it.id == provider.id },
            fetchModels = { baseUrl, apiKey -> vm.fetchModels(baseUrl, apiKey) },
            onDismiss = { editingProvider = null },
            onSave = {
                vm.updateProvider(it)
                editingProvider = null
            },
        )
    }
}

@Composable
private fun StepButton(label: String, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .size(30.dp)
            .clip(RoundedCornerShape(10.dp))
            .background(ShkmColors.SurfaceVariant)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(label, fontSize = 17.sp, color = ShkmColors.Primary, fontWeight = FontWeight.Medium)
    }
}

@Composable
private fun SectionTitle(text: String) {
    Text(
        text = text,
        fontSize = 12.sp,
        fontWeight = FontWeight.Medium,
        color = ShkmColors.TextSecondary,
        modifier = Modifier.padding(top = 8.dp, start = 4.dp),
    )
}

@Composable
private fun ProviderEditorDialog(
    initial: ProviderConfig,
    isNew: Boolean,
    fetchModels: suspend (String, String) -> Result<List<String>>,
    onDismiss: () -> Unit,
    onSave: (ProviderConfig) -> Unit,
) {
    var name by remember { mutableStateOf(initial.name) }
    var baseUrl by remember { mutableStateOf(initial.baseUrl) }
    var apiKey by remember { mutableStateOf(initial.apiKey) }
    var model by remember { mutableStateOf(initial.model) }
    var temperature by remember { mutableStateOf(initial.temperature.toString()) }
    val scope = rememberCoroutineScope()
    var models by remember { mutableStateOf<List<String>?>(null) }
    var fetching by remember { mutableStateOf(false) }
    var fetchMessage by remember { mutableStateOf<String?>(null) }

    Dialog(onDismissRequest = onDismiss) {
        Surface(
            shape = RoundedCornerShape(24.dp),
            color = ShkmColors.Surface,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(modifier = Modifier.padding(18.dp).verticalScroll(rememberScrollState())) {
                Text(
                    text = if (isNew) "添加服务商" else "编辑服务商",
                    fontSize = 17.sp,
                    fontWeight = FontWeight.Bold,
                    color = ShkmColors.TextPrimary,
                )
                Spacer(Modifier.height(12.dp))
                DialogField("名称", name) { name = it }
                DialogField("Base URL（OpenAI 兼容，通常以 /v1 结尾）", baseUrl, mono = true) { baseUrl = it }
                DialogField("API Key", apiKey, password = true) { apiKey = it }
                DialogField("模型名称", model) { model = it }

                // 拉取模型列表（参考 AiCode 的模型管理）
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = if (models != null) "模型（${models!!.size}）" else "模型列表",
                        fontSize = 12.sp,
                        color = ShkmColors.TextSecondary,
                        modifier = Modifier.weight(1f),
                    )
                    TextButton(
                        onClick = {
                            if (fetching) return@TextButton
                            fetching = true
                            fetchMessage = null
                            scope.launch {
                                fetchModels(baseUrl, apiKey).onSuccess { list ->
                                    models = list
                                    fetchMessage = if (list.isEmpty()) "接口返回空列表" else null
                                }.onFailure { error ->
                                    models = null
                                    fetchMessage = error.message ?: "拉取失败"
                                }
                                fetching = false
                            }
                        },
                    ) {
                        if (fetching) {
                            CircularProgressIndicator(
                                modifier = Modifier.size(14.dp),
                                strokeWidth = 1.5.dp,
                                color = ShkmColors.Primary,
                            )
                        } else {
                            Icon(Icons.Outlined.Refresh, contentDescription = null, tint = ShkmColors.Primary, modifier = Modifier.size(16.dp))
                        }
                        Spacer(Modifier.width(4.dp))
                        Text("拉取模型", color = ShkmColors.Primary, fontSize = 12.sp)
                    }
                }
                fetchMessage?.let {
                    Text(it, fontSize = 11.sp, color = ShkmColors.Error, modifier = Modifier.padding(bottom = 6.dp))
                }
                models?.let { list ->
                    if (list.isNotEmpty()) {
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .heightIn(max = 168.dp)
                                .padding(bottom = 8.dp)
                                .verticalScroll(rememberScrollState()),
                        ) {
                            list.forEach { item ->
                                val selected = item == model
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(vertical = 1.dp)
                                        .clip(RoundedCornerShape(10.dp))
                                        .background(if (selected) ShkmColors.PrimarySoft else ShkmColors.SurfaceVariant)
                                        .clickable { model = item }
                                        .padding(horizontal = 10.dp, vertical = 8.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Text(
                                        text = item,
                                        fontSize = 12.sp,
                                        fontFamily = FontFamily.Monospace,
                                        color = if (selected) ShkmColors.Primary else ShkmColors.TextPrimary,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier.weight(1f),
                                    )
                                    if (selected) {
                                        Icon(
                                            Icons.Outlined.Check,
                                            contentDescription = "已选择",
                                            tint = ShkmColors.Primary,
                                            modifier = Modifier.size(16.dp),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }

                DialogField("温度（0~2）", temperature, keyboardType = KeyboardType.Decimal) { temperature = it }
                Spacer(Modifier.height(8.dp))
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                    TextButton(onClick = onDismiss) { Text("取消", color = ShkmColors.TextSecondary) }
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
        shape = RoundedCornerShape(14.dp),
        textStyle = MaterialTheme.typography.bodyMedium.copy(
            fontFamily = if (mono) FontFamily.Monospace else FontFamily.Default,
            color = ShkmColors.TextPrimary,
        ),
        visualTransformation = if (password) PasswordVisualTransformation() else VisualTransformation.None,
        keyboardOptions = KeyboardOptions(keyboardType = if (password) KeyboardType.Password else keyboardType),
        colors = settingFieldColors(),
    )
}

@Composable
private fun settingFieldColors() = TextFieldDefaults.colors(
    focusedContainerColor = ShkmColors.SurfaceVariant,
    unfocusedContainerColor = ShkmColors.SurfaceVariant,
    focusedIndicatorColor = ShkmColors.Primary,
    unfocusedIndicatorColor = ShkmColors.Border,
    cursorColor = ShkmColors.Primary,
    focusedTextColor = ShkmColors.TextPrimary,
    unfocusedTextColor = ShkmColors.TextPrimary,
    focusedLabelColor = ShkmColors.TextSecondary,
    unfocusedLabelColor = ShkmColors.TextSecondary,
)
