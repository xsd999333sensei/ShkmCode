# Pi coding agent (install in the container)

[Pi](https://pi.dev/) is a minimal, extensible terminal coding agent that can run inside ShkmCode's PRoot Linux container. It supports **MCP** and the built-in **Codemode** JavaScript sandbox for composing tool calls.

## Install

Run `shkmcode` in the terminal and choose **Pi 编码智能体（Node.js + Pi CLI）**, or run:

```sh
~/.shkmcode/scripts/install-pi.sh
```

The script installs Node.js and runs `npm install -g --ignore-scripts @earendil-works/pi-coding-agent`. Pi requires Node.js >= 22.19.

## Use

```sh
cd ~/workspace/<project>
pi
```

Run `/login` inside Pi on first start to configure a model/API key. Config lives in `~/.pi/agent/settings.json` and `~/.pi/agent/mcp.json`.

Enable Codemode by adding `"defaultTools": ["+codemode"]` to `~/.pi/agent/settings.json` (or run `pi --tools +codemode`). MCP servers are configured in `~/.pi/agent/mcp.json`; their tools are exposed to Codemode by default and can be called as `tools.mcp__<server>__<tool>(args)`.

Pi intentionally has no subagents, permission popups, plan mode, built-in todos, or background bash: use tmux, extensions, Pi packages, or `TODO.md` when you need them.
