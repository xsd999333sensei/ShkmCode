package com.aicode.feature.agent.presentation.component

import com.aicode.feature.agent.domain.model.ReasoningEffort
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Codex 风格微光曲线的形状校验：与 openai/codex `shimmer.rs` 的 `0.5*(1+cos(PI*d))` 一致，
 * 中心最亮、两端归零、左右对称；并校验思考档位 → 微光速度倍率保持单调递增。
 *
 * 纯 JVM 测试，不依赖 Compose / Robolectric。
 */
class ShimmerIntensityTest {

    @Test
    fun center_isPeakBrightness() {
        assertEquals(1f, shimmerIntensity(0f), 1e-6f)
    }

    @Test
    fun edges_andBeyond_areZero() {
        assertEquals(0f, shimmerIntensity(-1f), 1e-6f)
        assertEquals(0f, shimmerIntensity(1f), 1e-6f)
        // 光带之外强制归零，避免渐变采样越界时把字整段点亮
        assertEquals(0f, shimmerIntensity(-1.5f), 1e-6f)
        assertEquals(0f, shimmerIntensity(2f), 1e-6f)
    }

    @Test
    fun symmetric_aroundCenter() {
        for (d in listOf(0.1f, 0.25f, 0.5f, 0.75f, 0.9f)) {
            assertEquals(shimmerIntensity(d), shimmerIntensity(-d), 1e-6f)
        }
    }

    @Test
    fun monotonically_decreases_fromCenter() {
        var previous = shimmerIntensity(0f)
        for (i in 1..20) {
            val current = shimmerIntensity(i / 20f)
            assertTrue("亮度应随距离单调下降：d=${i / 20f}", current <= previous + 1e-6f)
            previous = current
        }
    }

    @Test
    fun quarterDistance_isHalfBrightness() {
        // cos(PI/2)=0 → 0.5*(1+0)=0.5，验证曲线不是线性三角波
        assertEquals(0.5f, shimmerIntensity(0.5f), 1e-6f)
    }

    @Test
    fun reasoningEffort_speedFactor_strictlyIncreasing() {
        val factors = ReasoningEffort.entries.map { it.meteorSpeedFactor() }
        assertEquals(ReasoningEffort.entries.size, factors.size)
        for (i in 1 until factors.size) {
            assertTrue(
                "档位 ${ReasoningEffort.entries[i - 1]} 应慢于 ${ReasoningEffort.entries[i]}",
                factors[i] > factors[i - 1]
            )
        }
    }
}
