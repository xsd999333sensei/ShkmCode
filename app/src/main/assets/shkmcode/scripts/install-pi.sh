#!/bin/sh
# 容器内手动安装/更新 Pi CLI：~/.shkmcode/scripts/install-pi.sh
# 需要 Node.js >= 22.19 与 npm；没有 Node 时先在终端运行 `shkmcode` 选择「Pi 编码智能体」或「Node.js」场景。
set -e
PKG="${PI_NPM_PACKAGE:-@earendil-works/pi-coding-agent}"
if ! command -v npm >/dev/null 2>&1; then
    echo "未找到 npm：请先在终端执行 shkmcode 安装 Node.js（或选择 Pi 编码智能体场景）" >&2
    exit 1
fi
if command -v node >/dev/null 2>&1; then
    major=$(node -v | sed 's/^v//' | cut -d. -f1)
    if [ -n "$major" ] && [ "$major" -lt 22 ] 2>/dev/null; then
        echo "警告：Pi 需要 Node.js >= 22.19，当前 $(node -v)。" >&2
    fi
fi
echo "正在安装 Pi CLI：$PKG ..."
npm install -g --ignore-scripts "$PKG"
if command -v pi >/dev/null 2>&1; then
    echo "Pi 已安装：$(pi --version 2>/dev/null || echo pi)"
    echo "首次使用请在项目目录运行 pi，然后输入 /login 配置模型；"
    echo "启用 Codemode：在 ~/.pi/agent/settings.json 中加入 {\"defaultTools\":[\"+codemode\"]}。"
else
    echo "安装完成，但 pi 不在 PATH：请把 $(npm prefix -g)/bin 加入 PATH。" >&2
fi
