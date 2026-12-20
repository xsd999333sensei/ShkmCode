#!/bin/sh
# 场景：Pi 编码智能体（Node.js + npm + Pi CLI，https://pi.dev/）
# Pi 是极简可扩展的终端 Agent：MCP + Codemode 内置，不内置子代理/计划模式/权限弹窗/待办，
# 需要时通过 Pi 扩展、包或 tmux 自行组合。
scenario_name_pi() { echo "Pi 编码智能体（内置 Agent · Node.js + Pi CLI · 推荐）"; }
install_scenario_pi() {
    install_light_runtimes "node" || return $?
    echo ""
    echo "正在安装 tmux（后台/长时会话管理，替代内置后台终端）..."
    pkg_add tmux || echo "${C_YELLOW}tmux 安装失败，可稍后手动安装（apk add tmux / apt-get install -y tmux）。${C_RESET}"
    echo ""
    echo "正在安装 Pi CLI（@earendil-works/pi-coding-agent）..."
    if command -v node >/dev/null 2>&1; then
        node_major=$(node -v 2>/dev/null | sed 's/^v//' | cut -d. -f1)
        if [ -n "$node_major" ] && [ "$node_major" -lt 22 ] 2>/dev/null; then
            echo "${C_YELLOW}提示：Pi 需要 Node.js >= 22.19，当前版本 $(node -v)。如运行 pi 报错，请升级 Node（如 apt 源可安装 nodejs-current 或使用 nvm）。${C_RESET}"
        fi
    fi
    if [ -z "$PI_NPM_PACKAGE" ]; then PI_NPM_PACKAGE="@earendil-works/pi-coding-agent"; fi
    npm install -g --ignore-scripts "$PI_NPM_PACKAGE" || {
        echo "${C_RED}Pi CLI 安装失败。可检查网络后手动执行：npm install -g --ignore-scripts @earendil-works/pi-coding-agent${C_RESET}"
        return 1
    }
    NPM_BIN="$(npm prefix -g 2>/dev/null)/bin"
    for rc in "$HOME/.profile" "$HOME/.bashrc"; do
        [ -f "$rc" ] || : > "$rc"
        grep -q "npm-global-bin" "$rc" 2>/dev/null || {
            echo "" >> "$rc"
            echo "# npm-global-bin: 全局 npm 命令（rea / pi）" >> "$rc"
            echo "export PATH=\"$NPM_BIN:\$PATH\"" >> "$rc"
        }
    done
    if command -v pi >/dev/null 2>&1; then
        # 在容器 PATH 固定目录 /root/.shkmcode/bin 放一个包装脚本，任何新终端无需 source profile 也能直接运行 pi
        PI_BIN="$(command -v pi)"
        mkdir -p "$HOME/.shkmcode/bin"
        printf '#!/bin/sh\nexec "%s" "$@"\n' "$PI_BIN" > "$HOME/.shkmcode/bin/pi"
        chmod +x "$HOME/.shkmcode/bin/pi" 2>/dev/null || true
        echo ""
        echo "${C_GREEN}Pi CLI 已安装：$(pi --version 2>/dev/null || echo pi)${C_RESET}"
        echo "  使用：进入项目目录执行 ${C_BOLD}pi${C_RESET}；首次运行输入 ${C_BOLD}/login${C_RESET} 配置模型"
        echo "  配置目录：~/.pi/agent/（settings.json / mcp.json）"
        echo "  启用 Codemode：在 ~/.pi/agent/settings.json 写入 {\"defaultTools\":[\"+codemode\"]} 或用 pi --tools +codemode"
    else
        echo "${C_YELLOW}npm 全局 bin 不在 PATH 中：请把 \$(npm prefix -g)/bin 加入 PATH（通常为 /usr/local/bin 或 ~/.npm-global/bin）。${C_RESET}"
        return 1
    fi
    return 0
}
