# ShkmCode 权限模式

输入栏左侧的权限徽标显示当前模式，点击弹出三种模式选择：

## 1. 计划（PLAN）
- 只读探索与制定方案，用于阅读代码、调研和设计方案。
- 拦截 `writeFile`、`editFile`、`Bash`、`Shizuku`、`terminal` 写操作等修改类工具调用（返回 `tool_plan_mode_denied`）。
- 可通过 `planMode` 工具申请退出，用户批准后恢复进入前的模式。

## 2. 工作区权限（BUILD，默认）
- 允许读写当前工作区中的文件，并在工作区容器环境中执行命令、构建与测试。
- 以下操作会被直接拦截（返回 `tool_workspace_mode_denied`）：
  - `Shizuku` 工具（宿主 Android 设备操作）
  - 具备 `MODIFY_AGENT_CONFIG` / `MODIFY_CONTAINER_ENV` / `EXTERNAL_TOOL` 能力的工具（如 `manageMcp`、`memory` 写入、外部 MCP 动态工具等）
  - 文件工具（`readFile` / `writeFile` / `editFile` / `list` / `search`）访问工作区之外的路径，例如 `/etc/...`、`~/` 非工作区目录或 `..` 越界
- 工作区内的常规文件读写与容器命令仍遵循原有授权规则（必要时弹窗确认、支持「始终允许」记忆）。

## 3. 完整权限（AUTO）
- 拥有设备完整权限：自动放行工具调用，可修改工作文件、修改环境、执行任意命令并调用 `Shizuku` 等设备级工具。
- 仅用户可在界面手动切换进入，AI 无法通过 `planMode` 进入。
- 灾难性删除（根目录/系统目录/工作区根目录整体删除、难静态判定的破坏性命令）默认仍被安全拦截，可加 `elevate: true` 申请一次性授权；可在「设置 → 工具授权 → 安全防护 → 禁用安全拦截」关闭。
- 目标（Goal）自主运行期间按完整权限放行工具调用（仍保留灾难性安全防护）。
