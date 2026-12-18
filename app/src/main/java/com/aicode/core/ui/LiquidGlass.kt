package com.aicode.core.ui

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.sin

/**
 * 液态玻璃（Liquid Glass）UI 基础组件：参考 AndroidLiquidGlass / iOS 26 的玻璃材质语言，
 * 用主题色推导半透明渐变填充、高光描边、顶部高光与柔和投影，不引入额外三方依赖。
 */

/** 当前是否浅色主题。 */
@Composable
internal fun liquidIsLight(): Boolean = MaterialTheme.colorScheme.background.luminance() > 0.5f

/**
 * 全局液态渐变背景：在页面底色上叠加缓慢流动的柔和光斑。
 * 页面/Scaffold 设为透明时透出，玻璃卡片后面的光斑会被半透明材质“折射”出层次。
 */
@Composable
fun LiquidBackdrop(modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    val isLight = liquidIsLight()
    val primary = scheme.primary
    val secondary = scheme.secondary
    val tertiary = scheme.tertiary
    val transition = rememberInfiniteTransition(label = "liquid-backdrop")
    val phase by transition.animateFloat(
        initialValue = 0f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(
            animation = tween(durationMillis = 18_000, easing = LinearEasing),
            repeatMode = RepeatMode.Reverse,
        ),
        label = "liquid-phase",
    )
    Canvas(modifier = modifier.fillMaxSize()) {
        val w = size.width
        val h = size.height
        val drift = sin(phase * Math.PI.toFloat())
        val alphaBoost = if (isLight) 1f else 0.85f
        // 左上主光斑
        drawLiquidBlob(
            center = Offset(w * (0.12f + 0.10f * drift), h * (0.10f + 0.06f * phase)),
            radius = w * 0.62f,
            color = primary.copy(alpha = 0.20f * alphaBoost),
        )
        // 右上副光斑
        drawLiquidBlob(
            center = Offset(w * (0.92f - 0.10f * drift), h * (0.30f + 0.10f * phase)),
            radius = w * 0.58f,
            color = secondary.copy(alpha = 0.16f * alphaBoost),
        )
        // 底部暖色光斑
        drawLiquidBlob(
            center = Offset(w * (0.48f + 0.16f * drift), h * (0.94f - 0.08f * phase)),
            radius = w * 0.72f,
            color = tertiary.copy(alpha = 0.14f * alphaBoost),
        )
        // 顶部高光
        drawLiquidBlob(
            center = Offset(w * 0.55f, h * 0.02f),
            radius = w * 0.50f,
            color = Color.White.copy(alpha = if (isLight) 0.35f else 0.06f),
        )
    }
}

private fun androidx.compose.ui.graphics.drawscope.DrawScope.drawLiquidBlob(
    center: Offset,
    radius: Float,
    color: Color,
) {
    drawCircle(
        brush = Brush.radialGradient(
            colors = listOf(color, color.copy(alpha = color.alpha * 0.45f), Color.Transparent),
            center = center,
            radius = radius,
        ),
        radius = radius,
        center = center,
    )
}

/**
 * 液态玻璃卡片/容器材质：
 * - 半透明竖向渐变填充（顶部更亮、底部更沉）
 * - 斜向高光描边（左上白高光 → 中间弱高光 → 右下主题色反光）
 * - 填充层上方的顶部柔光（不覆盖内容）
 * - 柔和彩色外阴影
 */
@Composable
fun Modifier.liquidGlass(
    shape: Shape = RoundedCornerShape(18.dp),
    fillAlpha: Float = 0.62f,
    shadowElevation: Dp = 12.dp,
    borderWidth: Dp = 1.dp,
    tint: Color? = null,
    fillColor: Color? = null,
): Modifier {
    val scheme = MaterialTheme.colorScheme
    val isLight = liquidIsLight()
    val surface = fillColor ?: scheme.surface
    val accent = tint ?: scheme.primary
    val fill = Brush.verticalGradient(
        listOf(
            surface.copy(alpha = (fillAlpha + 0.16f).coerceAtMost(0.95f)),
            surface.copy(alpha = fillAlpha.coerceAtLeast(0.25f)),
            surface.copy(alpha = (fillAlpha - 0.08f).coerceAtLeast(0.20f)),
        )
    )
    val borderBrush = Brush.linearGradient(
        listOf(
            Color.White.copy(alpha = if (isLight) 0.95f else 0.46f),
            Color.White.copy(alpha = if (isLight) 0.30f else 0.12f),
            accent.copy(alpha = if (isLight) 0.22f else 0.32f),
            Color.White.copy(alpha = if (isLight) 0.55f else 0.20f),
        )
    )
    val sheenAlpha = if (isLight) 0.24f else 0.10f
    return this
        .shadow(
            elevation = shadowElevation,
            shape = shape,
            clip = false,
            ambientColor = accent.copy(alpha = if (isLight) 0.20f else 0.30f),
            spotColor = Color.Black.copy(alpha = if (isLight) 0.14f else 0.35f),
        )
        .clip(shape)
        .background(fill, shape)
        .drawBehind {
            drawRect(
                brush = Brush.verticalGradient(
                    colors = listOf(Color.White.copy(alpha = sheenAlpha), Color.Transparent),
                    startY = 0f,
                    endY = size.height * 0.46f,
                )
            )
        }
        .border(borderWidth, borderBrush, shape)
}

/**
 * 顶部顶栏/悬浮工具条/侧栏的液态玻璃材质：半透明磨砂 + 底部高光发丝线。
 * [dense] 为 true 时提高不透明度（用于侧栏等承载长列表文字的区域，保证可读性）。
 */
@Composable
fun Modifier.liquidGlassBar(bottomHighlight: Boolean = true, dense: Boolean = false): Modifier {
    val scheme = MaterialTheme.colorScheme
    val isLight = liquidIsLight()
    val fill = Brush.verticalGradient(
        if (dense) {
            listOf(
                scheme.surface.copy(alpha = if (isLight) 0.92f else 0.86f),
                scheme.surface.copy(alpha = if (isLight) 0.80f else 0.74f),
            )
        } else {
            listOf(
                scheme.surface.copy(alpha = if (isLight) 0.82f else 0.72f),
                scheme.surface.copy(alpha = if (isLight) 0.52f else 0.42f),
            )
        }
    )
    val lineBrush = Brush.horizontalGradient(
        listOf(
            Color.Transparent,
            Color.White.copy(alpha = if (isLight) 0.85f else 0.25f),
            scheme.primary.copy(alpha = 0.30f),
            Color.Transparent,
        )
    )
    return this
        .background(fill)
        .drawWithContent {
            drawContent()
            if (bottomHighlight) {
                drawLine(
                    brush = lineBrush,
                    start = Offset(0f, size.height - 1.5f),
                    end = Offset(size.width, size.height - 1.5f),
                    strokeWidth = 1.5f,
                )
            }
        }
}
