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
import android.app.ActivityManager
import android.content.Context
import android.provider.Settings
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlin.math.cos
import kotlin.math.sin
import kotlin.random.Random

/**
 * 液态玻璃（Liquid Glass）UI 基础组件：参考 AndroidLiquidGlass / iOS 26 的玻璃材质语言，
 * 用主题色推导半透明渐变填充、高光描边、顶部高光与柔和投影，不引入额外三方依赖。
 */

/** 当前是否浅色主题。 */
@Composable
internal fun liquidIsLight(): Boolean = MaterialTheme.colorScheme.background.luminance() > 0.5f

/** 背景星空中的一颗星（归一化坐标 + 闪烁参数）。 */
private data class StarSpec(
    val x: Float,
    val y: Float,
    val radiusDp: Float,
    val phase: Float,
    val twinkleSpeed: Float,
    val baseAlpha: Float,
    val bright: Boolean,
)

/** 背景中的一颗流星（周期、延迟、起点与方向）。 */
private data class MeteorSpec(
    val periodSec: Float,
    val offsetSec: Float,
    val startX: Float,
    val startY: Float,
    val angleDeg: Float,
    val tailRatio: Float,
    val durationSec: Float,
)

/** 根据设备屏幕面积与低内存标记计算星空/流星数量，兼顾观感与中低端设备帧率。 */
private fun starMeteorBudget(screenWidthDp: Int, screenHeightDp: Int, lowRam: Boolean): Pair<Int, Int> {
    val area = screenWidthDp * screenHeightDp
    return when {
        lowRam -> 52 to 2
        area < 360 * 640 -> 64 to 2
        area < 400 * 800 -> 84 to 3
        area < 600 * 1000 -> 120 to 5
        area < 840 * 1200 -> 150 to 6
        else -> 180 to 8
    }
}

/** 固定种子生成归一化星空（避免每次重组位置跳动）；数量由设备屏幕面积/内存决定。 */
private fun generateStars(count: Int): List<StarSpec> {
    val rnd = Random(0x5A41C0DE)
    return List(count) {
        val bright = rnd.nextFloat() < 0.16f
        StarSpec(
            x = rnd.nextFloat(),
            y = rnd.nextFloat(),
            radiusDp = if (bright) 1.3f + rnd.nextFloat() * 0.9f else 0.5f + rnd.nextFloat() * 0.8f,
            phase = rnd.nextFloat() * 6.2831853f,
            twinkleSpeed = 0.6f + rnd.nextFloat() * 2.2f,
            baseAlpha = if (bright) 0.75f + rnd.nextFloat() * 0.25f else 0.28f + rnd.nextFloat() * 0.5f,
            bright = bright,
        )
    }
}

/** 固定种子生成流星雨轨迹（周期错开，形成持续但稀疏的流星，按周期无限循环）。 */
private fun generateMeteors(count: Int): List<MeteorSpec> {
    val rnd = Random(0x70696B69)
    return List(count) {
        MeteorSpec(
            periodSec = 5.5f + it * 1.9f + rnd.nextFloat() * 2.2f,
            offsetSec = it * 1.7f + rnd.nextFloat() * 2.4f,
            startX = -0.12f + rnd.nextFloat() * 0.95f,
            startY = -0.18f + rnd.nextFloat() * 0.55f,
            angleDeg = 22f + rnd.nextFloat() * 34f,
            tailRatio = 0.09f + rnd.nextFloat() * 0.06f,
            durationSec = 0.9f + rnd.nextFloat() * 0.6f,
        )
    }
}

/**
 * 全局液态渐变 + 星空流星背景：
 * - 柔和流动的主题色光斑（液态玻璃的折射底色）
 * - 确定性星空（闪烁、亮星十字星芒）
 * - 5 颗错峰划过的流星（渐变拖尾 + 发光头部）
 * 用帧时钟在绘制阶段更新，不触发重组；浅色主题自动降低星点对比度保持可读性。
 */
@Composable
fun LiquidBackdrop(modifier: Modifier = Modifier) {
    val scheme = MaterialTheme.colorScheme
    val isLight = liquidIsLight()
    val primary = scheme.primary
    val secondary = scheme.secondary
    val tertiary = scheme.tertiary
    val context = LocalContext.current
    val configuration = LocalConfiguration.current
    val lowRam = remember {
        (context.getSystemService(Context.ACTIVITY_SERVICE) as? ActivityManager)?.isLowRamDevice == true
    }
    val animationsEnabled = remember {
        runCatching {
            Settings.Global.getFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) > 0f
        }.getOrDefault(true)
    }
    val (starCount, meteorCount) = remember(
        configuration.screenWidthDp,
        configuration.screenHeightDp,
        lowRam
    ) {
        starMeteorBudget(configuration.screenWidthDp, configuration.screenHeightDp, lowRam)
    }
    val stars = remember(starCount) { generateStars(starCount) }
    val meteors = remember(meteorCount) { generateMeteors(meteorCount) }
    val timeSec = remember { mutableFloatStateOf(0f) }
    LaunchedEffect(animationsEnabled, lowRam) {
        if (!animationsEnabled) return@LaunchedEffect
        var startNs = 0L
        var lastEmitNs = 0L
        val minFrameGapNs = if (lowRam) 32_000_000L else 0L
        while (true) {
            withFrameNanos { now ->
                if (startNs == 0L) startNs = now
                // 低内存设备约 30fps 刷新背景，普通设备跟随屏幕刷新率
                if (now - lastEmitNs >= minFrameGapNs) {
                    lastEmitNs = now
                    timeSec.floatValue = (now - startNs) / 1_000_000_000f
                }
            }
        }
    }
    Canvas(modifier = modifier.fillMaxSize()) {
        val t = timeSec.floatValue
        val w = size.width
        val h = size.height
        val phase = ((sin(t * 0.055f) + 1f) * 0.5f).coerceIn(0f, 1f)
        val drift = sin(phase * Math.PI.toFloat())
        val alphaBoost = if (isLight) 1f else 0.85f

        // ── 1. 液态主题光斑 ──
        drawLiquidBlob(
            center = Offset(w * (0.12f + 0.10f * drift), h * (0.10f + 0.06f * phase)),
            radius = w * 0.62f,
            color = primary.copy(alpha = 0.20f * alphaBoost),
        )
        drawLiquidBlob(
            center = Offset(w * (0.92f - 0.10f * drift), h * (0.30f + 0.10f * phase)),
            radius = w * 0.58f,
            color = secondary.copy(alpha = 0.16f * alphaBoost),
        )
        drawLiquidBlob(
            center = Offset(w * (0.48f + 0.16f * drift), h * (0.94f - 0.08f * phase)),
            radius = w * 0.72f,
            color = tertiary.copy(alpha = 0.14f * alphaBoost),
        )
        drawLiquidBlob(
            center = Offset(w * 0.55f, h * 0.02f),
            radius = w * 0.50f,
            color = Color.White.copy(alpha = if (isLight) 0.35f else 0.06f),
        )

        // ── 2. 银河/星云斜带 ──
        drawRect(
            brush = Brush.linearGradient(
                colors = listOf(
                    Color.Transparent,
                    (if (isLight) primary else secondary).copy(alpha = if (isLight) 0.045f else 0.075f),
                    (if (isLight) secondary else primary).copy(alpha = if (isLight) 0.035f else 0.055f),
                    Color.Transparent,
                ),
                start = Offset(0f, 0f),
                end = Offset(w, h),
            )
        )

        // ── 3. 闪烁星空 ──
        val starBaseColor = if (isLight) Color(0xFF2B4C8C) else Color.White
        val starAccentColor = if (isLight) primary else secondary
        for (star in stars) {
            val twinkle = 0.55f + 0.45f * sin(t * star.twinkleSpeed + star.phase)
            val alpha = (star.baseAlpha * twinkle * (if (isLight) 0.42f else 0.95f)).coerceIn(0f, 1f)
            if (alpha <= 0.01f) continue
            val center = Offset(star.x * w, star.y * h)
            val radius = star.radiusDp.dp.toPx()
            val color = if (star.bright) starAccentColor else starBaseColor
            drawCircle(color = color.copy(alpha = alpha), radius = radius, center = center)
            if (star.bright && !isLight) {
                // 亮星十字星芒
                val arm = radius * 2.8f
                drawLine(
                    color = color.copy(alpha = alpha * 0.55f),
                    start = Offset(center.x - arm, center.y),
                    end = Offset(center.x + arm, center.y),
                    strokeWidth = radius * 0.5f,
                    cap = StrokeCap.Round,
                )
                drawLine(
                    color = color.copy(alpha = alpha * 0.55f),
                    start = Offset(center.x, center.y - arm),
                    end = Offset(center.x, center.y + arm),
                    strokeWidth = radius * 0.5f,
                    cap = StrokeCap.Round,
                )
                drawCircle(color = Color.White.copy(alpha = alpha * 0.35f), radius = radius * 1.8f, center = center)
            }
        }

        // ── 4. 流星雨（拖尾 + 发光头部，按周期无限循环；关闭系统动画时隐藏） ──
        if (!animationsEnabled) return@Canvas
        val meteorTailColor = primary
        val meteorHeadColor = if (isLight) primary else Color.White
        for (meteor in meteors) {
            val raw = (t + meteor.offsetSec) / meteor.periodSec
            val cyclePos = raw - kotlin.math.floor(raw)
            val activeFraction = meteor.durationSec / meteor.periodSec
            if (cyclePos > activeFraction) continue
            val u = (cyclePos / activeFraction).coerceIn(0f, 1f)
            val fade = sin(u * Math.PI.toFloat()).coerceIn(0f, 1f)
            if (fade <= 0.02f) continue
            val angle = Math.toRadians(meteor.angleDeg.toDouble())
            val dirX = cos(angle).toFloat()
            val dirY = sin(angle).toFloat()
            val travel = (w + h) * 0.85f
            val start = Offset(meteor.startX * w, meteor.startY * h)
            val head = Offset(start.x + dirX * travel * u, start.y + dirY * travel * u)
            val tailLen = w * meteor.tailRatio
            val tail = Offset(head.x - dirX * tailLen, head.y - dirY * tailLen)
            val tailAlpha = (if (isLight) 0.52f else 0.80f) * fade
            val tailBrush = Brush.linearGradient(
                colors = listOf(
                    Color.Transparent,
                    meteorTailColor.copy(alpha = tailAlpha * 0.35f),
                    meteorTailColor.copy(alpha = tailAlpha * 0.85f),
                    meteorHeadColor.copy(alpha = tailAlpha),
                ),
                start = tail,
                end = head,
            )
            drawLine(
                brush = tailBrush,
                start = tail,
                end = head,
                strokeWidth = if (isLight) 1.8.dp.toPx() else 2.4.dp.toPx(),
                cap = StrokeCap.Round,
            )
            // 头部光晕与亮核
            drawCircle(
                color = meteorTailColor.copy(alpha = tailAlpha * 0.30f),
                radius = 7.dp.toPx(),
                center = head,
            )
            drawCircle(
                color = meteorHeadColor.copy(alpha = tailAlpha * 0.85f),
                radius = 2.4.dp.toPx(),
                center = head,
            )
            drawCircle(
                color = Color.White.copy(alpha = tailAlpha * 0.95f),
                radius = 1.2.dp.toPx(),
                center = head,
            )
        }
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
