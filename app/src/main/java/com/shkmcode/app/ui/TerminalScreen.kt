package com.shkmcode.app.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.Send
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.shkmcode.app.ui.theme.ShkmColors
import com.shkmcode.app.ui.theme.glass

@Composable
fun TerminalScreen(vm: AppViewModel) {
    var input by rememberSaveable { mutableStateOf("") }
    val listState = rememberLazyListState()

    LaunchedEffect(vm.terminalLines.size) {
        val count = listState.layoutInfo.totalItemsCount
        if (count > 0) listState.scrollToItem(count - 1)
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text("终端", style = MaterialTheme.typography.titleMedium)
                Text(
                    text = "工作区 /${vm.terminalCwd} · Android sh",
                    fontSize = 11.sp,
                    fontFamily = FontFamily.Monospace,
                    color = ShkmColors.OnSurfaceMuted,
                )
            }
            IconButton(onClick = { vm.clearTerminal() }) {
                Icon(Icons.Outlined.DeleteOutline, contentDescription = "清空终端", tint = ShkmColors.OnSurfaceMuted)
            }
        }

        Box(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .padding(horizontal = 12.dp)
                .glass(RoundedCornerShape(16.dp)),
        ) {
            if (vm.terminalLines.isEmpty()) {
                Column(
                    modifier = Modifier.align(Alignment.Center).padding(20.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text("$", fontSize = 22.sp, fontFamily = FontFamily.Monospace, color = ShkmColors.Primary)
                    Spacer(Modifier.size(8.dp))
                    Text(
                        text = "在工作区里执行 shell 命令\n例如 ls / pwd / cat 文件名 / git status\ncd 可切换目录，clear 清屏",
                        fontSize = 12.sp,
                        lineHeight = 19.sp,
                        color = ShkmColors.OnSurfaceMuted,
                    )
                }
            } else {
                LazyColumn(
                    state = listState,
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(12.dp),
                    verticalArrangement = Arrangement.spacedBy(5.dp),
                ) {
                    itemsIndexed(vm.terminalLines, key = { index, _ -> index }) { _, line ->
                        when (line.kind) {
                            "input" -> Text(
                                text = "$ ${line.text}",
                                fontSize = 12.5.sp,
                                lineHeight = 18.sp,
                                fontFamily = FontFamily.Monospace,
                                color = ShkmColors.Primary,
                            )
                            "error" -> Text(
                                text = line.text,
                                fontSize = 12.5.sp,
                                lineHeight = 18.sp,
                                fontFamily = FontFamily.Monospace,
                                color = ShkmColors.Error,
                            )
                            else -> SelectionContainer {
                                Text(
                                    text = line.text.ifEmpty { "（无输出）" },
                                    fontSize = 12.5.sp,
                                    lineHeight = 18.sp,
                                    fontFamily = FontFamily.Monospace,
                                    color = Color(0xFFCFE0EC),
                                )
                            }
                        }
                    }
                }
            }
        }

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 12.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = "$",
                fontSize = 15.sp,
                fontFamily = FontFamily.Monospace,
                color = ShkmColors.Primary,
                modifier = Modifier.padding(start = 6.dp, end = 8.dp),
            )
            OutlinedTextField(
                value = input,
                onValueChange = { input = it },
                modifier = Modifier.weight(1f),
                placeholder = { Text("输入命令…", color = ShkmColors.OnSurfaceMuted, fontSize = 13.sp) },
                singleLine = true,
                textStyle = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace, fontSize = 13.sp),
                shape = RoundedCornerShape(20.dp),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = {
                    if (input.isNotBlank() && !vm.terminalRunning) {
                        vm.runTerminalCommand(input)
                        input = ""
                    }
                }),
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
            Spacer(Modifier.width(6.dp))
            if (vm.terminalRunning) {
                CircularProgressIndicator(
                    modifier = Modifier.size(22.dp),
                    color = ShkmColors.Primary,
                    strokeWidth = 2.dp,
                )
            } else {
                IconButton(
                    onClick = {
                        if (input.isNotBlank()) {
                            vm.runTerminalCommand(input)
                            input = ""
                        }
                    },
                    enabled = input.isNotBlank(),
                ) {
                    Icon(
                        Icons.Outlined.Send,
                        contentDescription = "执行",
                        tint = if (input.isNotBlank()) ShkmColors.Primary else ShkmColors.OnSurfaceMuted,
                    )
                }
            }
        }
    }
}
