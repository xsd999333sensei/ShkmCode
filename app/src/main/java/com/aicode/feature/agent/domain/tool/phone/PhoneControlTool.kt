package com.aicode.feature.agent.domain.tool.phone

import android.accessibilityservice.AccessibilityService
import android.content.Context
import android.content.Intent
import android.graphics.Path
import android.os.Bundle
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityWindowInfo
import com.aicode.core.util.FileLogger
import com.aicode.feature.agent.domain.phone.PhoneAccessibilityService
import com.aicode.feature.agent.domain.tool.AgentTool
import com.aicode.feature.agent.domain.tool.ParameterType
import com.aicode.feature.agent.domain.tool.ToolCapability
import com.aicode.feature.agent.domain.tool.ToolParameter
import com.aicode.feature.agent.domain.tool.ToolResult
import dagger.hilt.android.qualifiers.ApplicationContext
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import javax.inject.Inject
import javax.inject.Singleton

/**
 * 手机操控工具（参考 DSH Go 的移动端控制能力）：通过无障碍服务查看界面、点击、输入、滑动、启动应用。
 *
 * 使用前用户需在应用内阅读免责声明并手动开启无障碍服务；因使用本功能（含 AI 自动操作）
 * 产生的一切后果由使用者自行承担，开发者不承担责任。
 */
@Singleton
class PhoneControlTool @Inject constructor(
    @param:ApplicationContext private val context: Context
) : AgentTool() {

    private data class LaunchAppEntry(val label: String, val pkg: String)

    private companion object {
        const val TAG = "PhoneControlTool"
        const val MAX_DUMP_NODES = 160
        const val MAX_TREE_DEPTH = 12
        const val MAX_RESULT_CHARS = 24_000
    }

    override val name = "phone"

    override val description =
        "操控 Android 手机界面（需用户已阅读应用内免责声明并开启 ShkmCode 无障碍服务）：" +
            "action=dump 查看当前界面控件树；tap_text/tap_desc/tap_id 点击对应控件；tap_xy 按坐标点击；" +
            "swipe 滑动；input_text 向焦点输入框输入文本；back/home/recents 系统导航；open_app 启动应用（支持包名或应用名称，如 微信/com.tencent.mm）；" +
            "list_apps 列出可启动应用。仅用于用户明确授权的设备自动化与辅助操作；使用本功能产生的一切后果由使用者自行承担。"

    override val capabilities = setOf(ToolCapability.EXECUTE_COMMANDS)

    override val parameters: Map<String, ToolParameter> = mapOf(
        "action" to ToolParameter(
            name = "action",
            type = ParameterType.STRING,
            description = "要执行的动作：dump / tap_text / tap_desc / tap_id / tap_xy / swipe / input_text / back / home / recents / open_app / list_apps",
            required = true,
            enum = listOf(
                "dump", "tap_text", "tap_desc", "tap_id", "tap_xy", "swipe",
                "input_text", "back", "home", "recents", "open_app", "list_apps"
            )
        ),
        "text" to ToolParameter(
            name = "text",
            type = ParameterType.STRING,
            description = "tap_text/tap_desc 要查找匹配的文字或描述；input_text 要输入的文本",
            required = false
        ),
        "x" to ToolParameter("x", ParameterType.INTEGER, "tap_xy 的 X 坐标（屏幕像素）", required = false),
        "y" to ToolParameter("y", ParameterType.INTEGER, "tap_xy 的 Y 坐标（屏幕像素）", required = false),
        "x2" to ToolParameter("x2", ParameterType.INTEGER, "swipe 终点 X 坐标", required = false),
        "y2" to ToolParameter("y2", ParameterType.INTEGER, "swipe 终点 Y 坐标", required = false),
        "duration_ms" to ToolParameter("duration_ms", ParameterType.INTEGER, "swipe 持续时间（毫秒，默认 300）", required = false),
        "package_name" to ToolParameter("package_name", ParameterType.STRING, "open_app 要启动的应用包名或应用名称（如 微信），或 list_apps 的过滤关键词", required = false),
        "query" to ToolParameter("query", ParameterType.STRING, "id 查找匹配：控件 resource-id（可部分匹配）", required = false)
    )

    override suspend fun execute(args: Map<String, JsonElement>): ToolResult = withContext(Dispatchers.Main) {
        val service = PhoneAccessibilityService.instance
        if (service == null) {
            return@withContext ToolResult.Error(
                "手机操控无障碍服务未开启。请先进入 ShkmCode「设置 → 应用权限 → 手机操控」，阅读免责声明后开启无障碍服务。",
                code = "PHONE_CONTROL_NOT_ENABLED"
            )
        }
        val action = args["action"]?.jsonPrimitive?.contentOrNull?.trim()?.lowercase()
            ?: return@withContext ToolResult.Error("缺少参数：action")
        try {
            val result: String = when (action) {
                "dump" -> dumpUi(service)
                "tap_text" -> {
                    val query = args["text"]?.jsonPrimitive?.contentOrNull.orEmpty()
                    if (query.isBlank()) return@withContext ToolResult.Error("tap_text 缺少参数：text")
                    tapNode(service, query, byDesc = false)
                }
                "tap_desc" -> {
                    val query = args["text"]?.jsonPrimitive?.contentOrNull
                        ?: args["query"]?.jsonPrimitive?.contentOrNull.orEmpty()
                    if (query.isBlank()) return@withContext ToolResult.Error("tap_desc 缺少参数：text")
                    tapNode(service, query, byDesc = true)
                }
                "tap_id" -> {
                    val query = args["query"]?.jsonPrimitive?.contentOrNull
                        ?: args["text"]?.jsonPrimitive?.contentOrNull.orEmpty()
                    if (query.isBlank()) return@withContext ToolResult.Error("tap_id 缺少参数：query")
                    tapNode(service, query, byId = true)
                }
                "tap_xy" -> {
                    val x = args["x"]?.jsonPrimitive?.contentOrNull?.toFloatOrNull()
                        ?: return@withContext ToolResult.Error("tap_xy 缺少参数：x")
                    val y = args["y"]?.jsonPrimitive?.contentOrNull?.toFloatOrNull()
                        ?: return@withContext ToolResult.Error("tap_xy 缺少参数：y")
                    dispatchTap(service, x, y)
                }
                "swipe" -> {
                    val x1 = args["x"]?.jsonPrimitive?.contentOrNull?.toFloatOrNull()
                        ?: return@withContext ToolResult.Error("swipe 缺少参数：x")
                    val y1 = args["y"]?.jsonPrimitive?.contentOrNull?.toFloatOrNull()
                        ?: return@withContext ToolResult.Error("swipe 缺少参数：y")
                    val x2 = args["x2"]?.jsonPrimitive?.contentOrNull?.toFloatOrNull()
                        ?: return@withContext ToolResult.Error("swipe 缺少参数：x2")
                    val y2 = args["y2"]?.jsonPrimitive?.contentOrNull?.toFloatOrNull()
                        ?: return@withContext ToolResult.Error("swipe 缺少参数：y2")
                    val duration = (args["duration_ms"]?.jsonPrimitive?.contentOrNull?.toLongOrNull() ?: 300L)
                        .coerceIn(80L, 3_000L)
                    dispatchSwipe(service, x1, y1, x2, y2, duration)
                }
                "input_text" -> {
                    val text = args["text"]?.jsonPrimitive?.contentOrNull.orEmpty()
                    inputText(service, text)
                }
                "back" -> globalAction(service, AccessibilityService.GLOBAL_ACTION_BACK, "返回")
                "home" -> globalAction(service, AccessibilityService.GLOBAL_ACTION_HOME, "主页")
                "recents" -> globalAction(service, AccessibilityService.GLOBAL_ACTION_RECENTS, "最近任务")
                "open_app" -> {
                    val pkg = args["package_name"]?.jsonPrimitive?.contentOrNull?.trim().orEmpty()
                    if (pkg.isBlank()) return@withContext ToolResult.Error("open_app 缺少参数：package_name")
                    openApp(service, pkg)
                }
                "list_apps" -> listApps(args["package_name"]?.jsonPrimitive?.contentOrNull.orEmpty())
                else -> return@withContext ToolResult.Error("未知 action：$action")
            }
            ToolResult.Success(JsonPrimitive(result.take(MAX_RESULT_CHARS)))
        } catch (e: Exception) {
            FileLogger.e(TAG, "手机操控执行失败: $action", e)
            ToolResult.Error("手机操控失败：${e.message ?: e.javaClass.simpleName}", code = "PHONE_CONTROL_FAILED")
        }
    }

    private fun dumpUi(service: PhoneAccessibilityService): String {
        val root = service.activeRoot() ?: return "当前没有活动窗口"
        val sb = StringBuilder()
        var count = 0
        val stack = ArrayDeque<Pair<AccessibilityNodeInfo, Int>>()
        stack.addLast(root to 0)
        while (stack.isNotEmpty() && count < MAX_DUMP_NODES) {
            val (node, depth) = stack.removeLast()
            if (depth > MAX_TREE_DEPTH) continue
            val text = node.text?.toString()?.trim().orEmpty()
            val desc = node.contentDescription?.toString()?.trim().orEmpty()
            val id = node.viewIdResourceName?.substringAfterLast('/').orEmpty()
            val cls = node.className?.toString()?.substringAfterLast('.').orEmpty()
            val clickable = node.isClickable
            val editable = node.isEditable
            val bounds = android.graphics.Rect()
            node.getBoundsInScreen(bounds)
            val useful = text.isNotEmpty() || desc.isNotEmpty() || clickable || editable || (depth == 0)
            if (useful) {
                count++
                sb.append("[$count] ")
                if (text.isNotEmpty()) sb.append("text=\"").append(text.take(120)).append("\" ")
                if (desc.isNotEmpty()) sb.append("desc=\"").append(desc.take(120)).append("\" ")
                if (id.isNotEmpty()) sb.append("id=").append(id).append(" ")
                if (cls.isNotEmpty()) sb.append("class=").append(cls).append(" ")
                if (clickable) sb.append("clickable ")
                if (editable) sb.append("editable ")
                sb.append("bounds=[").append(bounds.left).append(',').append(bounds.top)
                    .append("][").append(bounds.right).append(',').append(bounds.bottom).append("]\n")
            }
            for (i in node.childCount - 1 downTo 0) {
                val child = runCatching { node.getChild(i) }.getOrNull() ?: continue
                stack.addLast(child to depth + 1)
            }
        }
        if (sb.isEmpty()) return "当前窗口没有可识别的界面控件"
        val pkg = runCatching { root.packageName?.toString() }.getOrNull().orEmpty()
        return buildString {
            if (pkg.isNotEmpty()) append("当前应用：").append(pkg).append('\n')
            append(sb.toString().trimEnd())
            if (count >= MAX_DUMP_NODES) append("\n…（控件过多，已截断至 $MAX_DUMP_NODES 项）")
        }
    }

    private fun tapNode(
        service: PhoneAccessibilityService,
        query: String,
        byDesc: Boolean = false,
        byId: Boolean = false
    ): String {
        val root = service.activeRoot() ?: return "当前没有活动窗口"
        val target = findNode(root, query, byDesc, byId)
            ?: return "未找到匹配控件：$query"
        val clickTarget = findClickable(target) ?: target
        val ok = clickTarget.performAction(AccessibilityNodeInfo.ACTION_CLICK)
        val label = target.text?.toString() ?: target.contentDescription?.toString() ?: query
        return if (ok) "已点击控件：$label" else "找到控件「$label」但点击未生效（可能不可点击）"
    }

    private fun findNode(
        root: AccessibilityNodeInfo,
        query: String,
        byDesc: Boolean,
        byId: Boolean
    ): AccessibilityNodeInfo? {
        val queue = ArrayDeque<AccessibilityNodeInfo>()
        queue.add(root)
        var visited = 0
        while (queue.isNotEmpty() && visited < 600) {
            val node = queue.removeFirst()
            visited++
            val matched = when {
                byId -> node.viewIdResourceName?.let { it == query || it.endsWith("/$query") || it.contains(query, ignoreCase = true) } == true
                byDesc -> node.contentDescription?.toString()?.contains(query, ignoreCase = true) == true
                else -> node.text?.toString()?.contains(query, ignoreCase = true) == true ||
                    node.contentDescription?.toString()?.contains(query, ignoreCase = true) == true
            }
            if (matched) return node
            for (i in 0 until node.childCount) {
                val child = runCatching { node.getChild(i) }.getOrNull() ?: continue
                queue.addLast(child)
            }
        }
        return null
    }

    private fun findClickable(node: AccessibilityNodeInfo): AccessibilityNodeInfo? {
        var current: AccessibilityNodeInfo? = node
        var depth = 0
        while (current != null && depth < 5) {
            if (current.isClickable) return current
            current = runCatching { current?.parent }.getOrNull()
            depth++
        }
        return null
    }

    private fun dispatchTap(service: PhoneAccessibilityService, x: Float, y: Float): String {
        val path = Path().apply { moveTo(x, y) }
        val gesture = android.accessibilityservice.GestureDescription.Builder()
            .addStroke(android.accessibilityservice.GestureDescription.StrokeDescription(path, 0L, 60L))
            .build()
        val ok = service.dispatchGesture(gesture, null, null)
        return if (ok) "已点击坐标 ($x, $y)" else "点击手势派发失败"
    }

    private fun dispatchSwipe(
        service: PhoneAccessibilityService,
        x1: Float, y1: Float, x2: Float, y2: Float,
        durationMs: Long
    ): String {
        val path = Path().apply { moveTo(x1, y1); lineTo(x2, y2) }
        val gesture = android.accessibilityservice.GestureDescription.Builder()
            .addStroke(android.accessibilityservice.GestureDescription.StrokeDescription(path, 0L, durationMs))
            .build()
        val ok = service.dispatchGesture(gesture, null, null)
        return if (ok) "已滑动 ($x1, $y1) → ($x2, $y2)" else "滑动手势派发失败"
    }

    private fun inputText(service: PhoneAccessibilityService, text: String): String {
        val root = service.activeRoot() ?: return "当前没有活动窗口"
        var editable: AccessibilityNodeInfo? = null
        val queue = ArrayDeque<AccessibilityNodeInfo>()
        queue.add(root)
        var visited = 0
        while (queue.isNotEmpty() && visited < 600) {
            val node = queue.removeFirst()
            visited++
            if (node.isEditable && node.isFocusable) {
                editable = node
                break
            }
            if (node.isEditable) editable = node
            for (i in 0 until node.childCount) {
                runCatching { node.getChild(i) }.getOrNull()?.let { queue.addLast(it) }
            }
        }
        val target = editable ?: return "未找到可输入的输入框（请先点击输入框获取焦点）"
        target.performAction(AccessibilityNodeInfo.ACTION_FOCUS)
        val bundle = Bundle().apply {
            putCharSequence(AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, text)
        }
        val ok = target.performAction(AccessibilityNodeInfo.ACTION_SET_TEXT, bundle)
        return if (ok) "已输入文本（${text.length} 字）" else "设置输入框文本失败"
    }

    private fun globalAction(service: PhoneAccessibilityService, action: Int, label: String): String {
        val ok = service.performGlobalAction(action)
        return if (ok) "已执行：$label" else "执行系统动作失败：$label"
    }

    private fun openApp(service: PhoneAccessibilityService, query: String): String {
        val input = query.trim()
        if (input.isEmpty()) return "缺少应用包名或名称"
        val pm = context.packageManager
        fun launchForPackage(pkg: String): Intent? {
            val intent = pm.getLaunchIntentForPackage(pkg) ?: pm.getLeanbackLaunchIntentForPackage(pkg) ?: return null
            return intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED)
        }
        var launchPackage = input
        var launchIntent = launchForPackage(input)
        var launchLabel = input
        if (launchIntent == null) {
            // 按应用名称查找（Android 11+ 需 QUERY_ALL_PACKAGES 才能看到微信等其它应用）
            val activities = runCatching {
                pm.queryIntentActivities(Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER), 0)
            }.getOrDefault(emptyList())
            val entries = activities.mapNotNull { ri ->
                val pkg = ri.activityInfo.packageName
                val label = runCatching { ri.loadLabel(pm).toString() }.getOrDefault(pkg)
                LaunchAppEntry(label, pkg)
            }.distinctBy { it.pkg }
            val exact = entries.firstOrNull { it.label.equals(input, true) || it.pkg.equals(input, true) }
            val partial = entries.filter { it.label.contains(input, true) || it.pkg.contains(input, true) }
            val chosen = exact ?: partial.singleOrNull() ?: run {
                if (partial.size > 1) {
                    return "找到多个匹配「$input」的应用：" + partial.take(8).joinToString("、") { "${it.label}(${it.pkg})" } + "。请使用更精确的名称或包名"
                }
                return "未找到可启动的应用：$input（已声明 QUERY_ALL_PACKAGES；若仍找不到请确认应用已安装并可用 list_apps 查看）"
            }
            launchIntent = launchForPackage(chosen.pkg)
                ?: return "找到应用「${chosen.label}」(${chosen.pkg}) 但没有可启动的入口"
            launchPackage = chosen.pkg
            launchLabel = chosen.label
        }
        runCatching { service.startActivity(launchIntent) }.onFailure {
            return "启动应用失败：${it.message}"
        }
        return "已启动应用：$launchLabel ($launchPackage)"
    }

    private fun listApps(filter: String): String {
        val intent = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER)
        val activities = runCatching {
            context.packageManager.queryIntentActivities(intent, 0)
        }.getOrDefault(emptyList())
        val items = activities.mapNotNull { ri ->
            val label = runCatching { ri.loadLabel(context.packageManager).toString() }.getOrDefault(ri.activityInfo.packageName)
            val pkg = ri.activityInfo.packageName
            if (filter.isBlank() || label.contains(filter, ignoreCase = true) || pkg.contains(filter, ignoreCase = true)) {
                label to pkg
            } else null
        }.distinctBy { it.second }.sortedBy { it.first.lowercase() }
        if (items.isEmpty()) return "未找到匹配的应用"
        return items.joinToString("\n") { (label, pkg) -> "$label ($pkg)" }
    }
}
