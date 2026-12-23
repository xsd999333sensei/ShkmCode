#!/usr/bin/env bash
# 在 WSL (Ubuntu 24.04) 执行：ShkmCode（Rust 重写版 v3）交叉编译。
# 默认同时编 arm64-v8a（真机）与 x86_64（模拟器验证）；
# 输出：build/rust-jniLibs/{arm64-v8a,x86_64}/libshkmcode.so
#
# 16KB 页对齐：Android 15+ 的 16KB 页设备要求 ELF LOAD 段按 16KB 对齐，
# 链接时通过 -Wl,-z,max-page-size=16384 写入 p_align=0x4000（配合打包脚本 zipalign -P 16）。
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-/mnt/e/Android/Sdk/ndk/28.2.13676358}"
# target 放 WSL ext4，避免 /mnt/d 的 9p I/O 拖慢编译
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/shkmcode-rust-target}"
chmod +x "$ROOT/scripts/linux-android-clang.sh" "$ROOT/scripts/linux-android-clang-x86_64.sh"

cd "$ROOT"
OUT="$ROOT/build/rust-jniLibs"
mkdir -p "$OUT/arm64-v8a" "$OUT/x86_64"

# ring 等含 C/汇编的依赖经 cc crate 编译，需指定 Android 目标的编译器包装脚本
AR_BIN="$(command -v llvm-ar || command -v ar || echo ar)"
export CC_aarch64_linux_android="$ROOT/scripts/linux-android-clang.sh"
export AR_aarch64_linux_android="$AR_BIN"
export CC_x86_64_linux_android="$ROOT/scripts/linux-android-clang-x86_64.sh"
export AR_x86_64_linux_android="$AR_BIN"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ROOT/scripts/linux-android-clang.sh"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER="$ROOT/scripts/linux-android-clang-x86_64.sh"

PAGE_FLAGS="-C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384"

# arm64-v8a（真机）
RUSTFLAGS="$PAGE_FLAGS" cargo build --release --target aarch64-linux-android -p shkmcode-app
cp "$CARGO_TARGET_DIR/aarch64-linux-android/release/libshkmcode.so" \
   "$OUT/arm64-v8a/libshkmcode.so"

# x86_64（模拟器运行验证）
RUSTFLAGS="$PAGE_FLAGS" cargo build --release --target x86_64-linux-android -p shkmcode-app
cp "$CARGO_TARGET_DIR/x86_64-linux-android/release/libshkmcode.so" \
   "$OUT/x86_64/libshkmcode.so"

ls -lh "$OUT"/*/libshkmcode.so
