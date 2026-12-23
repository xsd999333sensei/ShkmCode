#!/usr/bin/env bash
# WSL 内以系统 clang 充当 Android x86_64 链接器（x86_64 模拟器验证用）。
set -euo pipefail
NDK="${ANDROID_NDK_HOME:-/mnt/e/Android/Sdk/ndk/28.2.13676358}"
PREBUILT="$NDK/toolchains/llvm/prebuilt/windows-x86_64"
SYSROOT="$PREBUILT/sysroot"
RUNTIME_LIB="$PREBUILT/lib/clang/19/lib/linux/x86_64"
exec /usr/bin/clang --target=x86_64-linux-android33 --sysroot="$SYSROOT" \
    -L"$RUNTIME_LIB" "$@"
