package com.shkmcode.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.outlined.ChatBubbleOutline
import androidx.compose.material.icons.outlined.FolderOpen
import androidx.compose.material.icons.outlined.Settings
import androidx.compose.material.icons.outlined.Terminal
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.NavigationBarItemDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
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
            contentColor = Color(0xFFE8F1F7),
            bottomBar = {
                NavigationBar(containerColor = Color(0xD90C151C)) {
                    ShkmTab.entries.forEach { item ->
                        NavigationBarItem(
                            selected = tab == item,
                            onClick = { tab = item },
                            icon = { Icon(item.icon, contentDescription = item.label, modifier = Modifier.size(22.dp)) },
                            label = { Text(item.label, fontSize = 11.sp) },
                            colors = NavigationBarItemDefaults.colors(
                                selectedIconColor = ShkmColors.Primary,
                                selectedTextColor = ShkmColors.Primary,
                                indicatorColor = ShkmColors.Primary.copy(alpha = 0.14f),
                                unselectedIconColor = ShkmColors.OnSurfaceMuted,
                                unselectedTextColor = ShkmColors.OnSurfaceMuted,
                            ),
                        )
                    }
                }
            },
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
