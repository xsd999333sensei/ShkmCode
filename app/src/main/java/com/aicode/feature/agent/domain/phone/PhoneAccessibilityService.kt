package com.aicode.feature.agent.domain.phone

import android.accessibilityservice.AccessibilityService
import android.view.accessibility.AccessibilityEvent
import android.view.accessibility.AccessibilityNodeInfo

/**
 * 手机操控无障碍服务：为 `phone` 工具提供读取界面控件树与模拟操作的能力。
 * 需用户在系统设置中手动开启，工具只执行用户/AI 明确请求的操作；使用后果由用户承担。
 */
class PhoneAccessibilityService : AccessibilityService() {

    override fun onServiceConnected() {
        super.onServiceConnected()
        instance = this
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        // 仅按需读取当前窗口，不订阅事件流，降低耗电。
    }

    override fun onInterrupt() {}

    override fun onDestroy() {
        if (instance === this) instance = null
        super.onDestroy()
    }

    fun activeRoot(): AccessibilityNodeInfo? = runCatching { rootInActiveWindow }.getOrNull()

    companion object {
        @Volatile
        var instance: PhoneAccessibilityService? = null
            private set

        fun isRunning(): Boolean = instance != null
    }
}
