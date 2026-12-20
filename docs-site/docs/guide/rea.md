# REA 逆向工程工具（容器内全局使用）

[REA](https://github.com/morluto/rea)（Reverse Engineer Anything）是一套终端 / MCP 逆向分析工具：可拆解 APK/安装包、Electron/JS 应用、PE/ELF 二进制、固件、.NET 程序，并可通过 MCP 供 Agent 调用。

## 安装

- 在终端运行 `shkmcode` → 选择 **REA 逆向工具（rea-agents CLI + MCP）**；
- 或直接运行脚本：`~/.shkmcode/scripts/install-rea.sh`。

脚本会安装 Node.js 并执行 `npm install -g --ignore-scripts rea-agents`，同时把 npm 全局 bin 目录写入 `~/.profile` 与 `~/.bashrc`，新开终端即可全局使用 `rea`。

验证：

```sh
rea --version
rea doctor
```

## 常用命令

```sh
# 分析 JS/Electron 应用（无需原生引擎）
rea analyze-javascript-application /path/to/app --json

# 查看 APK/归档清单与签名
rea inspect-artifact /path/to/app.apk --json
rea inspect-apk-signature /path/to/app.apk --json

# 启动 MCP server（stdio）
rea mcp
```

原生反编译需要引擎（Ghidra / IDA / JADX 等），可在终端或 `rea doctor` 中查看可用引擎并按其提示配置。

## 作为 MCP 接入 Pi（推荐）

编辑 `~/.pi/agent/mcp.json`：

```json
{
  "mcpServers": {
    "rea": {
      "command": "rea",
      "args": ["mcp"]
    }
  }
}
```

重启 Pi 或 `/reload` 后，Pi 即可在 Codemode 中通过 `tools.mcp__rea__*` 调用 REA 的分析工具（MCP 工具默认由 Codemode 暴露）。

## 备注

- REA 与 ShkmCode 内置 Agent 的 MCP 管理（`manageMcp`）也兼容：可把 `rea mcp` 作为本地 stdio MCP 服务器加入 ShkmCode 的 MCP 配置。
- 需要网络下载 npm 包与引擎；首次运行 `rea` 会初始化其工作目录（`~/.rea`）。
