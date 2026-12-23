#!/usr/bin/env bash
# WSL 内以系统 clang 充当 Android aarch64 链接器。
# Windows 版 Android SDK 自带 NDK 的 sysroot / CRT / 桩库是跨平台的，但缺少
# linux-x86_64 的 clang 可执行文件；这里用系统 clang 18 + NDK 的 sysroot/compiler-rt。
set -euo pipefail
NDK="${ANDROID_NDK_HOME:-/mnt/e/Android/Sdk/ndk/28.2.13676358}"
PREBUILT="$NDK/toolchains/llvm/prebuilt/windows-x86_64"
SYSROOT="$PREBUILT/sysroot"
RUNTIME_LIB="$PREBUILT/lib/clang/19/lib/linux/aarch64"
exec /usr/bin/clang --target=aarch64-linux-android33 --sysroot="$SYSROOT" \
    -L"$RUNTIME_LIB" "$@"
