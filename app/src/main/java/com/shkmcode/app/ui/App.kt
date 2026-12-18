package com.shkmcode.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ChatBubbleOutline
import androidx.compose.material.icons.outlined.FolderOpen
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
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
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.shkmcode.app.ui.theme.ShkmColors
import com.shkmcode.app.ui.theme.shkmBackgroundBrush

enum class ShkmTab(val label: String, val icon: ImageVector) {
    Chat("对话", Icons.Outlined.ChatBubbleOutline),
    Files("文件", Icons.Outlined.FolderOpen),
    Terminal("终端", Icons.Outlined.Terminal),
    Settings("设置", Icons.Outlined.Settings),
}

@Composable
fun ShkmRoot(vm: AppViewModel = viewModel()) {
    var tab by rememberSaveable { mutableStateOf(ShkmTab.Chat) }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(shkmBackgroundBrush())
    ) {
        Scaffold(
            containerColor = Color.Transparent,
            contentColor = ShkmColors.TextPrimary,
            bottomBar = { FloatingBottomBar(current = tab, onSelect = { tab = it }) },
        ) { padding ->
            Box(modifier = Modifier.fillMaxSize().padding(padding)) {
                when (tab) {
                    ShkmTab.Chat -> ChatScreen(vm)
                    ShkmTab.Files -> FilesScreen(vm)
                    ShkmTab.Terminal -> TerminalScreen(vm)
                    ShkmTab.Settings -> SettingsScreen(vm)
                }
            }
        }
    }
}

/** 悬浮胶囊底部导航（参考 AiCode / RikkaHub 的圆角悬浮导航栏）。 */
@Composable
private fun FloatingBottomBar(current: ShkmTab, onSelect: (ShkmTab) -> Unit) {
    val shape = RoundedCornerShape(32.dp)
    Box(
        modifier = Modifier
            .fillMaxWidth()
            .navigationBarsPadding()
            .padding(horizontal = 40.dp, vertical = 10.dp),
        contentAlignment = Alignment.Center,
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(58.dp)
                .shadow(14.dp, shape, ambientColor = Color(0x221B2430), spotColor = Color(0x221B2430))
                .clip(shape)
                .background(Color.White)
                .border(1.dp, ShkmColors.Border, shape)
                .padding(4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            ShkmTab.entries.forEach { item ->
                val selected = item == current
                Row(
                    modifier = Modifier
                        .weight(1f)
                        .height(50.dp)
                        .clip(RoundedCornerShape(26.dp))
                        .background(if (selected) ShkmColors.PrimarySoft else Color.Transparent)
                        .clickable(
                            interactionSource = remember { MutableInteractionSource() },
                            indication = null,
                        ) { onSelect(item) },
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.Center,
                ) {
                    Icon(
                        imageVector = item.icon,
                        contentDescription = item.label,
                        tint = if (selected) ShkmColors.Primary else ShkmColors.TextSecondary,
                        modifier = Modifier.size(20.dp),
                    )
                    if (selected) {
                        Text(
                            text = item.label,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = ShkmColors.Primary,
                            modifier = Modifier.padding(start = 5.dp),
                        )
                    }
                }
            }
        }
    }
}
