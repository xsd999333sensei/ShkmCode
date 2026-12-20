# Pi 编码智能体（容器内安装与使用）

[Pi](https://pi.dev/) 是一个极简、可扩展的终端编码 Agent，可在 ShkmCode 的 PRoot Linux 容器中运行。Pi 支持 **MCP** 与内置 **Codemode**（在 JavaScript 沙箱中组合调用工具）。

## 安装

在 ShkmCode 终端（或 AI 让 AI 在容器内执行）：

1. 运行 `shkmcode` 打开环境安装菜单，选择 **Pi 编码智能体（Node.js + Pi CLI）**，脚本会安装 Node.js 并执行：
   ```sh
   npm install -g --ignore-scripts @earendil-works/pi-coding-agent
   ```
2. 也可以直接执行内置脚本：
   ```sh
   ~/.shkmcode/scripts/install-pi.sh
   ```
3. Pi 要求 **Node.js >= 22.19**；若容器内 Node 版本过低，请先升级（参考容器软件源内可用版本）。

## 启动与登录

```sh
cd ~/workspace/<项目>
pi
```

首次运行在 Pi 内输入 `/login` 配置模型/API Key，或通过环境变量提供 API Key。Pi 的配置目录为 `~/.pi/agent/`：
- `settings.json`：默认模型、默认工具、Codemode 开关等
- `mcp.json`：MCP 服务器（格式与常见 MCP 客户端一致）

## 启用 Codemode 与 MCP

在 `~/.pi/agent/settings.json` 加入（或项目内 `.pi/settings.json`）：

```json
{
  "defaultTools": ["+codemode"]
}
```

单次运行也可用 `pi --tools +codemode`。

MCP 服务器写入 `~/.pi/agent/mcp.json`，例如本地 stdio 或远程 HTTP：

```json
{
  "mcpServers": {
    "filesystem": {
      "command": "npx",
      "args": ["-y", "@modelcontextprotocol/server-filesystem", "."]
    }
  }
}
```

Pi 的 MCP 工具默认通过 Codemode 暴露（`tools.mcp__<server>__<tool>(args)`），脚本里可以用 `Promise.allSettled` 并行调用并过滤大结果；在 `mcp.json` 中为单个服务器设置 `"toolExposure": "direct"` 可直接声明给模型。Codemode 激活方式：连接带 `codemode` 暴露的 MCP 服务器、使用扩展注册的工具，或在 `defaultTools` 中加入 `+codemode`。

## 设计取舍（与 Pi 官网一致）

- **无子代理**：需要并行/隔离时用 tmux 启动多个 Pi 实例，或安装/编写扩展与 Pi 包
- **无权限弹窗**：Pi 本身不弹权限确认；可运行在容器中隔离，或通过扩展实现自己的确认流程
- **无计划模式**：用文件编写计划，或安装扩展/包实现
- **无内置待办事项**：使用 `TODO.md`，或用扩展实现
- **无后台 Bash**：用 tmux 保持可观测、可交互的后台会话

## 在 ShkmCode 里的使用建议

- 在 ShkmCode 终端中先安装 tmux：`apk add tmux`（Alpine）或 `apt-get install -y tmux`（Debian/Ubuntu），再 `tmux new -s pi` 启动 Pi，切走或断线后可 `tmux attach -t pi` 恢复
- Pi 与 ShkmCode 内置 Agent 可以并存：让内置 Agent 负责容器/文件操作，Pi 在终端里独立工作
- 需要 Pi 扩展时，将扩展放到 `~/.pi/agent/extensions/` 或通过 Pi 包安装；扩展可用 TypeScript/JavaScript 编写
