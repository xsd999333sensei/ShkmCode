#!/bin/sh
# 容器内手动安装/更新 REA（https://github.com/morluto/rea）
set -e
PKG="${REA_NPM_PACKAGE:-rea-agents}"
if ! command -v npm >/dev/null 2>&1; then
    echo "未找到 npm：请先在终端执行 shkmcode 安装 Node.js（或选择 REA 场景）" >&2
    exit 1
fi
echo "正在安装 REA：$PKG ..."
npm install -g --ignore-scripts "$PKG"
NPM_BIN="$(npm prefix -g 2>/dev/null)/bin"
for rc in "$HOME/.profile" "$HOME/.bashrc"; do
    [ -f "$rc" ] || : > "$rc"
    grep -q "npm-global-bin" "$rc" 2>/dev/null || {
        echo "" >> "$rc"
        echo "# npm-global-bin: 全局 npm 命令（rea / pi）" >> "$rc"
        echo "export PATH=\"$NPM_BIN:\$PATH\"" >> "$rc"
    }
done
if command -v rea >/dev/null 2>&1; then
    echo "REA 已安装：$(rea --version 2>/dev/null || echo rea)"
    echo "MCP 配置（Pi ~/.pi/agent/mcp.json）：{\"mcpServers\":{\"rea\":{\"command\":\"rea\",\"args\":[\"mcp\"]}}}"
else
    echo "已安装，请把 $NPM_BIN 加入 PATH（source ~/.profile）。"
fi
