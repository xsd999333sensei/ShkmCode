package com.shkmcode.app.ui

import androidx.compose.foundation.background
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
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ArrowBack
import androidx.compose.material.icons.outlined.CreateNewFolder
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.Folder
import androidx.compose.material.icons.outlined.InsertDriveFile
import androidx.compose.material.icons.outlined.NoteAdd
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Dialog
import com.shkmcode.app.ui.theme.ShkmColors
import com.shkmcode.app.ui.theme.glass

@Composable
fun FilesScreen(vm: AppViewModel) {
    var currentPath by remember { mutableStateOf("") }
    var refreshKey by remember { mutableStateOf(0) }
    var openFile by remember { mutableStateOf<String?>(null) }
    var showNewFolder by remember { mutableStateOf(false) }
    var showNewFile by remember { mutableStateOf(false) }

    val entries = remember(currentPath, refreshKey, vm.settings.workspacePath) {
        vm.listWorkspace(currentPath)
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 10.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            if (currentPath.isNotEmpty()) {
                IconButton(onClick = { currentPath = currentPath.substringBeforeLast('/', "") }) {
                    Icon(Icons.Outlined.ArrowBack, contentDescription = "上一级", tint = ShkmColors.TextPrimary)
                }
            } else {
                Spacer(Modifier.width(8.dp))
            }
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = "工作区文件",
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                    color = ShkmColors.TextPrimary,
                )
                Text(
                    text = "/$currentPath",
                    fontSize = 11.sp,
                    fontFamily = FontFamily.Monospace,
                    color = ShkmColors.TextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            IconButton(onClick = { showNewFile = true }) {
                Icon(Icons.Outlined.NoteAdd, contentDescription = "新建文件", tint = ShkmColors.TextPrimary)
            }
            IconButton(onClick = { showNewFolder = true }) {
                Icon(Icons.Outlined.CreateNewFolder, contentDescription = "新建文件夹", tint = ShkmColors.TextPrimary)
            }
            IconButton(onClick = { refreshKey++ }) {
                Icon(Icons.Outlined.Refresh, contentDescription = "刷新", tint = ShkmColors.TextPrimary)
            }
        }

        if (entries.isEmpty()) {
            Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
                Text("（空目录）", color = ShkmColors.TextSecondary, fontSize = 13.sp)
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 6.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(entries, key = { it.path }) { entry ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .glass(RoundedCornerShape(16.dp))
                            .clickable {
                                if (entry.isDirectory) currentPath = entry.path else openFile = entry.path
                            }
                            .padding(start = 12.dp, top = 10.dp, bottom = 10.dp, end = 4.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Box(
                            modifier = Modifier
                                .size(38.dp)
                                .clip(RoundedCornerShape(11.dp))
                                .background(if (entry.isDirectory) ShkmColors.PrimarySoft else ShkmColors.SurfaceVariant),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = if (entry.isDirectory) Icons.Outlined.Folder else Icons.Outlined.InsertDriveFile,
                                contentDescription = null,
                                tint = if (entry.isDirectory) ShkmColors.Primary else ShkmColors.TextSecondary,
                                modifier = Modifier.size(20.dp),
                            )
                        }
                        Spacer(Modifier.width(12.dp))
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = entry.name,
                                fontSize = 14.5.sp,
                                color = ShkmColors.TextPrimary,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            if (!entry.isDirectory) {
                                Text(
                                    text = formatSize(entry.size),
                                    fontSize = 11.sp,
                                    color = ShkmColors.TextSecondary,
                                )
                            }
                        }
                        IconButton(onClick = {
                            vm.deleteWorkspaceEntry(entry.path)
                            refreshKey++
                        }) {
                            Icon(
                                Icons.Outlined.DeleteOutline,
                                contentDescription = "删除",
                                tint = ShkmColors.TextSecondary,
                                modifier = Modifier.size(18.dp),
                            )
                        }
                    }
                }
            }
        }
    }

    openFile?.let { path ->
        FileEditorDialog(
            path = path,
            load = { vm.readWorkspaceFile(path) },
            save = { content -> vm.writeWorkspaceFile(path, content) },
            onDismiss = { openFile = null },
        )
    }

    if (showNewFile) {
        var name by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { showNewFile = false },
            containerColor = ShkmColors.Surface,
            title = { Text("新建文件", color = ShkmColors.TextPrimary, fontWeight = FontWeight.Bold) },
            text = {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    singleLine = true,
                    placeholder = { Text("例如 main.py 或 app/src/App.kt", color = ShkmColors.TextSecondary) },
                    colors = dialogFieldColors(),
                )
            },
            confirmButton = {
                TextButton(onClick = {
                    val trimmed = name.trim()
                    if (trimmed.isNotEmpty() && !trimmed.contains("..")) {
                        val target = if (currentPath.isEmpty()) trimmed else "$currentPath/$trimmed"
                        vm.createWorkspaceFile(target)
                        refreshKey++
                        openFile = target
                    }
                    showNewFile = false
                }) { Text("创建", color = ShkmColors.Primary) }
            },
            dismissButton = {
                TextButton(onClick = { showNewFile = false }) { Text("取消", color = ShkmColors.TextSecondary) }
            },
        )
    }

    if (showNewFolder) {
        var name by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { showNewFolder = false },
            containerColor = ShkmColors.Surface,
            title = { Text("新建文件夹", color = ShkmColors.TextPrimary, fontWeight = FontWeight.Bold) },
            text = {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    singleLine = true,
                    placeholder = { Text("文件夹名称", color = ShkmColors.TextSecondary) },
                    colors = dialogFieldColors(),
                )
            },
            confirmButton = {
                TextButton(onClick = {
                    val trimmed = name.trim()
                    if (trimmed.isNotEmpty() && !trimmed.contains("..")) {
                        val target = if (currentPath.isEmpty()) trimmed else "$currentPath/$trimmed"
                        vm.createWorkspaceDir(target)
                        refreshKey++
                    }
                    showNewFolder = false
                }) { Text("创建", color = ShkmColors.Primary) }
            },
            dismissButton = {
                TextButton(onClick = { showNewFolder = false }) { Text("取消", color = ShkmColors.TextSecondary) }
            },
        )
    }
}

@Composable
private fun FileEditorDialog(
    path: String,
    load: () -> Result<String>,
    save: (String) -> Result<Unit>,
    onDismiss: () -> Unit,
) {
    val initial = remember(path) { load() }
    var content by remember(path) { mutableStateOf(initial.getOrElse { "" }) }
    var message by remember(path) { mutableStateOf(initial.exceptionOrNull()?.message) }

    Dialog(onDismissRequest = onDismiss) {
        Surface(
            shape = RoundedCornerShape(24.dp),
            color = ShkmColors.Surface,
            modifier = Modifier.fillMaxWidth(),
        ) {
            Column(modifier = Modifier.padding(16.dp)) {
                Text(
                    text = path,
                    fontSize = 13.sp,
                    fontFamily = FontFamily.Monospace,
                    color = ShkmColors.Primary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Spacer(Modifier.height(10.dp))
                OutlinedTextField(
                    value = content,
                    onValueChange = { content = it },
                    modifier = Modifier.fillMaxWidth().heightIn(min = 220.dp, max = 420.dp),
                    textStyle = MaterialTheme.typography.bodySmall.copy(
                        fontFamily = FontFamily.Monospace,
                        lineHeight = 18.sp,
                        color = ShkmColors.TextPrimary,
                    ),
                    colors = dialogFieldColors(),
                )
                message?.let {
                    Spacer(Modifier.height(6.dp))
                    Text(
                        it,
                        fontSize = 12.sp,
                        color = if (it == "已保存") ShkmColors.Success else ShkmColors.Error,
                    )
                }
                Spacer(Modifier.height(10.dp))
                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                    TextButton(onClick = onDismiss) {
                        Text("取消", color = ShkmColors.TextSecondary)
                    }
                    Spacer(Modifier.width(6.dp))
                    TextButton(onClick = {
                        val result = save(content)
                        result.onSuccess {
                            message = "已保存"
                        }.onFailure {
                            message = it.message ?: "保存失败"
                        }
                    }) {
                        Text("保存", color = ShkmColors.Primary)
                    }
                }
            }
        }
    }
}

@Composable
private fun dialogFieldColors() = TextFieldDefaults.colors(
    focusedContainerColor = ShkmColors.SurfaceVariant,
    unfocusedContainerColor = ShkmColors.SurfaceVariant,
    focusedIndicatorColor = ShkmColors.Primary,
    unfocusedIndicatorColor = ShkmColors.Border,
    cursorColor = ShkmColors.Primary,
    focusedTextColor = ShkmColors.TextPrimary,
    unfocusedTextColor = ShkmColors.TextPrimary,
)

private fun formatSize(bytes: Long): String = when {
    bytes < 1024 -> "$bytes B"
    bytes < 1024 * 1024 -> "%.1f KB".format(bytes / 1024.0)
    else -> "%.1f MB".format(bytes / (1024.0 * 1024.0))
}
