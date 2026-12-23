<p align="center">
  <img src="app/src/main/res/drawable/ic_shkm_foreground.xml" width="96" alt="ShkmCode icon" />
  <h1 align="center">ShkmCode</h1>
  <p align="center">A Pi-route AI coding workstation on Android · Rust rewrite v3</p>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Platform-Android%2013--17-3DDC84?logo=android&logoColor=white" alt="Android 13–17" />
  <img src="https://img.shields.io/badge/Rust-1.100%2B-DEA584?logo=rust&logoColor=white" alt="Rust" />
  <img src="https://img.shields.io/badge/UI-egui%20%2F%20eframe-7F52FF" alt="egui/eframe" />
  <img src="https://img.shields.io/badge/APK-17MB%20(release)-success" alt="APK 17MB" />
  <img src="https://img.shields.io/badge/License-GPL--3.0-blue" alt="License GPL-3.0" />
</p>

---

## Overview

**ShkmCode v3.0.0** is a **pure Rust rewrite** of ShkmCode. It renders the original AiCode / ShkmCode liquid-glass starfield UI directly on Android's `NativeActivity` with `egui / eframe` (OpenGL) — the APK contains **no Kotlin/Java code (no classes.dex)**.

- Pi route kept from v2.x: no permission dialogs, no subagents, no plan mode; the workspace sandbox is the boundary and tools are auto-approved
- Full chat pipeline: OpenAI-compatible / Anthropic / Gemini, SSE streaming, reasoning content and tool-call loops
- Local workspace tools: `list_files`, `read_file`, `write_file`, `edit_file`, `search_code`, `run_command`
- Liquid-glass UI: starfield + galaxy band + meteor shower backdrop, Pi light/dark palettes, wide two-pane layout (chat + file tree)
- Codex-style thinking motion: cosine bell shimmer, trailing meteor, bouncing dots, 7-level effort flow track
- 16 provider presets (OpenAI / Anthropic / Google / DeepSeek / xAI / Qwen / Z.AI / Kimi / MiniMax / OpenRouter / OpenCode Go / NVIDIA NIM / MiMo / AiCode / SiliconFlow / Qiniu) + custom providers + online model fetching
- Dedicated pages for terminal, files & editor, Git, web fetch browser, extensions & plugins, MCP, backup/restore, about

APK: `ShkmCode-v3.0.0-release.apk` (~17 MB, `arm64-v8a` + `x86_64`, Android 13–17, 16 KB page aligned)

## Screenshots

| Chat (streaming) | Markdown + tool card | Light theme |
| --- | --- | --- |
| ![chat](docs/screenshots/rust-v3/chat-streaming.png) | ![chat2](docs/screenshots/rust-v3/chat-markdown-tools.png) | ![light](docs/screenshots/rust-v3/chat-light.png) |

| Reasoning effort sheet | Model sheet | Drawer (sessions) |
| --- | --- | --- |
| ![effort](docs/screenshots/rust-v3/reasoning-effort-sheet.png) | ![model](docs/screenshots/rust-v3/model-sheet.png) | ![drawer](docs/screenshots/rust-v3/drawer-sessions.png) |

| Wide two-pane | Providers | Provider editor |
| --- | --- | --- |
| ![wide](docs/screenshots/rust-v3/wide-two-pane.png) | ![providers](docs/screenshots/rust-v3/providers.png) | ![editor](docs/screenshots/rust-v3/provider-editor.png) |

More screenshots (settings, appearance, permissions, terminal, files, plugins, Git, browser, MCP, backup, about) live under `docs/screenshots/rust-v3/`.

## Build

Requirements: Rust (Android targets `aarch64-linux-android`, `x86_64-linux-android`), Android NDK r28, system clang on WSL Ubuntu 24.04, Android SDK build-tools 35.0.1 + platform 36, Python, Windows Git Bash for packaging, and `app/keystore.properties` + keystore for signing.

```bash
# Cross-compile (WSL, 16 KB max-page-size link flags applied automatically)
./scripts/rust-build-android.sh
# -> build/rust-jniLibs/{arm64-v8a,x86_64}/libshkmcode.so

# Package + align (zipalign -P 16 4) + sign (Windows Git Bash)
./scripts/rust-package-apk.sh
# -> build/rust-outputs/ShkmCode-v3.0.0-release.apk
```

Desktop debugging (WSLg / Linux / macOS) and tests:

```bash
cargo run -p shkmcode-app
cargo test -p shkmcode-core
cargo test -p shkmcode-app
# Dev hooks: SHKMCODE_DEMO=1, SHKMCODE_SCREEN=<name>, SHKMCODE_SHOT=/path.bmp,
# SHKMCODE_WIDTH / SHKMCODE_HEIGHT, SHKMCODE_DATA_DIR=...
```

Version single source of truth: `crates/shkmcode-core/src/identity.rs` (`VERSION_NAME = "3.0.0"`, `VERSION_CODE = 18`); the packaging script injects it into the APK.

The legacy Kotlin/Compose app (v2.x) is retained under `app/` as reference and resource/asset source. Gradle builds require **JDK 21** (bytecode target is still Java 17).

## Project layout

```
crates/shkmcode-core/   pure domain logic (identity, providers, settings, session, chat protocols + SSE,
                        workspace tools, permission policy, reasoning, shimmer/thinking, palette)
crates/shkmcode-app/    Android NativeActivity + egui UI and desktop debug binary
native/AndroidManifest.xml   pure Rust manifest (hasCode=false, minSdk 33, targetSdk 36, INTERNET only)
scripts/rust-*.sh       cross-compile and APK packaging
app/                    legacy Kotlin app, resources (res) and assets (prompts, container scripts, docs)
docs/screenshots/rust-v3/   UI screenshots captured from the desktop build
```

## Permissions & security

- Minimal permissions: `INTERNET`, `ACCESS_NETWORK_STATE` only.
- Requests go directly to the configured provider base URL; no relay server is bundled.
- API keys are stored in the private `settings.json` and masked in the editor.
- File tools are sandboxed to the workspace directory; `run_command` keeps the catastrophic-rm guard (toggleable in Settings → Tool permissions).
- Pi route auto-approves tool calls (same product decision as v2.x); the full three-mode policy engine is kept testable in `shkmcode-core::permission`.

## Relationship to Kotlin v2.x

Rust v3 replicates the core chat, settings, liquid-glass look and thinking animations, and replaces the container-hosted Pi CLI / Termux PTY / WebView plugin host with in-app local tools. Not yet ported from v2.x: PRoot container + rootfs install menus, MCP/Codemode client execution, Shizuku/Root/phone-control tools, WebView plugin pages/store, SSH/SFTP workspaces, LSP/TextMate editor features, ZIP backup import, Git credential/GitHub login. The MCP page edits `mcp.json` for external Pi CLI use; the Plugins page lists `plugins/*/plugin.json`.

## License

GPL-3.0 (see `LICENSE`, `NOTICE`, `THIRD_PARTY_NOTICES.md`). Built on the design legacy of [AiCode](https://github.com/jieapi/aicode) (GPL-3.0), Termux, Pi (pi.dev, MIT) and PiKit; Rust crates include egui/eframe (MIT/Apache-2.0), winit (Apache-2.0), ureq (MIT/Apache-2.0), rustls, ring, serde (MIT/Apache-2.0) and others.
