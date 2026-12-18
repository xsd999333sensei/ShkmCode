package com.shkmcode.app.ui

import android.graphics.Typeface
import android.view.inputmethod.InputMethodManager
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.DeleteOutline
import androidx.compose.material.icons.outlined.Keyboard
import androidx.compose.material.icons.outlined.Refresh
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import com.shkmcode.app.ui.theme.ShkmColors
import com.termux.view.TerminalView

/**
 * 真实 PTY 终端页：Termux 终端模拟器（terminal-emulator / terminal-view）+ 常用功能键行。
 * 参考 AiCode 的终端页交互。
 */
@Composable
fun TerminalScreen(vm: AppViewModel) {
    val controller = vm.terminalController
    val cwdPath = remember(vm.settings.workspacePath) { vm.workspaceDir().absolutePath }
    var ctrl by remember { mutableStateOf(false) }
    var alt by remember { mutableStateOf(false) }

    Column(modifier = Modifier.fillMaxSize()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(start = 16.dp, end = 6.dp, top = 8.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = "终端",
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                    color = ShkmColors.TextPrimary,
                )
                Text(
                    text = "PTY sh · $cwdPath",
                    fontSize = 11.sp,
                    fontFamily = FontFamily.Monospace,
                    color = ShkmColors.TextSecondary,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            IconButton(onClick = { controller.requestKeyboard() }) {
                Icon(Icons.Outlined.Keyboard, contentDescription = "键盘", tint = ShkmColors.TextPrimary)
            }
            IconButton(onClick = { controller.write("clear\n") }) {
                Icon(Icons.Outlined.DeleteOutline, contentDescription = "清屏", tint = ShkmColors.TextSecondary)
            }
            IconButton(onClick = { controller.restart(cwdPath) }) {
                Icon(Icons.Outlined.Refresh, contentDescription = "重启终端", tint = ShkmColors.TextPrimary)
            }
        }

        Box(
            modifier = Modifier
                .weight(1f)
                .fillMaxWidth()
                .padding(horizontal = 12.dp)
                .clip(RoundedCornerShape(20.dp))
                .background(ShkmColors.TerminalBg)
                .border(1.dp, ShkmColors.Border, RoundedCornerShape(20.dp)),
        ) {
            val context = LocalContext.current
            AndroidView(
                modifier = Modifier.fillMaxSize(),
                factory = { ctx ->
                    val view = TerminalView(ctx, null)
                    view.setBackgroundColor(0xFF0E1621.toInt())
                    view.clipToOutline = true
                    val density = ctx.resources.displayMetrics.density
                    view.setTextSize((13 * density).toInt())
                    view.setTypeface(Typeface.MONOSPACE)
                    view.setTerminalViewClient(controller.viewClient { view })
                    view.isFocusable = true
                    view.isFocusableInTouchMode = true
                    controller.bindView(view)
                    view.attachSession(controller.ensureSession(cwdPath))
                    view.post {
                        view.requestFocus()
                        val imm = ctx.getSystemService(android.content.Context.INPUT_METHOD_SERVICE) as? InputMethodManager
                        imm?.restartInput(view)
                    }
                    view
                },
                update = { view ->
                    view.setBackgroundColor(0xFF0E1621.toInt())
                    view.setTerminalViewClient(controller.viewClient { view })
                },
                onRelease = { view -> controller.unbindView(view) },
            )
        }

        // 功能键行（参考 AiCode 终端底部按键栏）
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .horizontalScroll(rememberScrollState())
                .padding(horizontal = 12.dp, vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            KeyChip("ESC") { controller.sendEscapeSequence("\u001b") }
            KeyChip("CTRL", active = ctrl) {
                ctrl = !ctrl
                controller.ctrlDown = ctrl
            }
            KeyChip("ALT", active = alt) {
                alt = !alt
                controller.altDown = alt
            }
            KeyChip("TAB") { controller.sendEscapeSequence("\t") }
            KeyChip("←") { controller.sendEscapeSequence("\u001b[D") }
            KeyChip("↑") { controller.sendEscapeSequence("\u001b[A") }
            KeyChip("↓") { controller.sendEscapeSequence("\u001b[B") }
            KeyChip("→") { controller.sendEscapeSequence("\u001b[C") }
            listOf("|", "~", "/", "-", "_", ">", ":", "$", "'", "\"").forEach { ch ->
                KeyChip(ch) { controller.write(ch) }
            }
            KeyChip("Clear") { controller.write("clear\n") }
        }
    }
}

@Composable
private fun KeyChip(label: String, active: Boolean = false, onClick: () -> Unit) {
    Text(
        text = label,
        fontSize = 11.sp,
        fontFamily = FontFamily.Monospace,
        fontWeight = if (active) FontWeight.Bold else FontWeight.Normal,
        color = if (active) Color.White else ShkmColors.TextPrimary,
        modifier = Modifier
            .clip(RoundedCornerShape(9.dp))
            .background(if (active) ShkmColors.Primary else ShkmColors.Surface)
            .border(1.dp, if (active) ShkmColors.Primary else ShkmColors.Border, RoundedCornerShape(9.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 11.dp, vertical = 7.dp),
    )
}
