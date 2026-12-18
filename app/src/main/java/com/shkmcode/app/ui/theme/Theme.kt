package com.shkmcode.app.ui.theme

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.unit.dp

object ShkmColors {
    val Background = Color(0xFF0B0F14)
    val BackgroundTop = Color(0xFF07151B)
    val BackgroundBottom = Color(0xFF0D1820)
    val Surface = Color(0xFF121A22)
    val Primary = Color(0xFF4DE8C2)
    val Secondary = Color(0xFF7BD8FF)
    val GlassFill = Color(0x14FFFFFF)
    val GlassFillStrong = Color(0x22FFFFFF)
    val GlassBorder = Color(0x33FFFFFF)
    val OnSurfaceMuted = Color(0xFF9FB0BF)
    val Error = Color(0xFFFF7A8A)
}

private val ShkmColorScheme = darkColorScheme(
    primary = ShkmColors.Primary,
    onPrimary = Color(0xFF04241C),
    primaryContainer = Color(0xFF123B33),
    onPrimaryContainer = Color(0xFFB5F5E4),
    secondary = ShkmColors.Secondary,
    onSecondary = Color(0xFF06202B),
    secondaryContainer = Color(0xFF123240),
    onSecondaryContainer = Color(0xFFCDEEFF),
    background = ShkmColors.Background,
    onBackground = Color(0xFFE8F1F7),
    surface = ShkmColors.Surface,
    onSurface = Color(0xFFE8F1F7),
    surfaceVariant = Color(0xFF18242E),
    onSurfaceVariant = ShkmColors.OnSurfaceMuted,
    outline = Color(0xFF3A4A57),
    error = ShkmColors.Error,
    onError = Color(0xFF2A0509),
)

@Composable
fun ShkmTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = ShkmColorScheme,
        typography = Typography(),
        content = content,
    )
}

/** 液态玻璃卡片样式：半透明填充 + 渐变描边 + 圆角裁切（参考 AndroidLiquidGlass / RikkaHub 质感）。 */
fun Modifier.glass(
    shape: Shape = RoundedCornerShape(20.dp),
    strong: Boolean = false,
): Modifier = this
    .clip(shape)
    .background(if (strong) ShkmColors.GlassFillStrong else ShkmColors.GlassFill)
    .border(
        width = 1.dp,
        brush = Brush.linearGradient(
            listOf(
                Color.White.copy(alpha = 0.35f),
                Color.White.copy(alpha = 0.06f),
                Color.White.copy(alpha = 0.18f),
            )
        ),
        shape = shape,
    )

fun shkmBackgroundBrush(): Brush = Brush.verticalGradient(
    listOf(ShkmColors.BackgroundTop, ShkmColors.Background, ShkmColors.BackgroundBottom)
)
