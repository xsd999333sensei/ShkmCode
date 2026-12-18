package com.shkmcode.app.ui.theme

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.dp

/** 清爽浅色风格（参考 AiCode / RikkaHub 的卡片与胶囊导航设计）。 */
object ShkmColors {
    val Background = Color(0xFFF6F8FB)
    val BackgroundBottom = Color(0xFFF1F4F9)
    val Surface = Color(0xFFFFFFFF)
    val SurfaceVariant = Color(0xFFF1F4F9)
    val Primary = Color(0xFF3D6FF2)
    val PrimarySoft = Color(0xFFE9F0FF)
    val TextPrimary = Color(0xFF1B2430)
    val TextSecondary = Color(0xFF7B8794)
    val Border = Color(0xFFE6EBF2)
    val Success = Color(0xFF1DB954)
    val SuccessSoft = Color(0xFFE6F7EC)
    val Error = Color(0xFFE5484D)
    val ErrorSoft = Color(0xFFFFEEEF)
    val CodeBg = Color(0xFFF2F5FA)
    val CodeText = Color(0xFF263B53)
    val TerminalBg = Color(0xFF0E1621)
    val TerminalText = Color(0xFFD5E2F0)

    // 旧字段名保留，便于平滑迁移
    val OnSurfaceMuted = TextSecondary
    val GlassFill = Surface
    val GlassFillStrong = SurfaceVariant
    val GlassBorder = Border
}

private val ShkmColorScheme = lightColorScheme(
    primary = ShkmColors.Primary,
    onPrimary = Color.White,
    primaryContainer = ShkmColors.PrimarySoft,
    onPrimaryContainer = Color(0xFF173577),
    secondary = Color(0xFF4D8DF7),
    onSecondary = Color.White,
    secondaryContainer = ShkmColors.PrimarySoft,
    onSecondaryContainer = Color(0xFF173577),
    background = ShkmColors.Background,
    onBackground = ShkmColors.TextPrimary,
    surface = ShkmColors.Surface,
    onSurface = ShkmColors.TextPrimary,
    surfaceVariant = ShkmColors.SurfaceVariant,
    onSurfaceVariant = ShkmColors.TextSecondary,
    outline = ShkmColors.Border,
    error = ShkmColors.Error,
    onError = Color.White,
)

@Composable
fun ShkmTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = ShkmColorScheme,
        typography = Typography(),
        content = content,
    )
}

/** 白色圆角卡片：1dp 浅灰描边（参考 AiCode 的列表卡片）。 */
fun Modifier.glass(
    shape: Shape = RoundedCornerShape(20.dp),
    strong: Boolean = false,
): Modifier = this
    .clip(shape)
    .background(if (strong) ShkmColors.SurfaceVariant else ShkmColors.Surface)
    .border(1.dp, ShkmColors.Border, shape)

fun shkmBackgroundBrush(): Brush = Brush.verticalGradient(
    listOf(Color.White, ShkmColors.Background, ShkmColors.BackgroundBottom)
)
