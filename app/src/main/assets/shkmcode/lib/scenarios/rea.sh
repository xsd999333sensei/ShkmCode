#!/bin/sh
# 场景：REA 逆向工程工具（https://github.com/morluto/rea）——全局安装 rea CLI 与 MCP server
scenario_name_rea() { echo "REA 逆向工具（rea-agents CLI + MCP）"; }
install_scenario_rea() {
    install_light_runtimes "node" || return $?
    echo ""
    echo "正在全局安装 REA（rea-agents）..."
    if [ -z "$PI_NPM_PACKAGE" ] && [ -z "$REA_NPM_PACKAGE" ]; then REA_NPM_PACKAGE="rea-agents"; fi
    npm install -g --ignore-scripts "${REA_NPM_PACKAGE:-rea-agents}" || {
        echo "${C_RED}REA 安装失败。可稍后手动执行：npm install -g rea-agents${C_RESET}"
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
    if command -v rea >/dev/null 2>&1; then
        REA_BIN="$(command -v rea)"
        mkdir -p "$HOME/.shkmcode/bin"
        printf '#!/bin/sh\nexec "%s" "$@"\n' "$REA_BIN" > "$HOME/.shkmcode/bin/rea"
        chmod +x "$HOME/.shkmcode/bin/rea" 2>/dev/null || true
        echo ""
        echo "${C_GREEN}REA 已安装：$(rea --version 2>/dev/null || echo rea)${C_RESET}"
        echo "  全局使用：rea --help / rea analyze-javascript-application <path> --json"
        echo "  MCP（Pi）：在 ~/.pi/agent/mcp.json 中加入"
        echo "    {\"mcpServers\":{\"rea\":{\"command\":\"rea\",\"args\":[\"mcp\"]}}}"
        echo "  更多见 ~/.shkmcode/docs/guide/rea.md"
    else
        echo "${C_YELLOW}rea 不在 PATH 中：请执行 source ~/.profile 或把 $NPM_BIN 加入 PATH。${C_RESET}"
        return 1
    fi
    return 0
}
