#!/usr/bin/env bash
# 在 Windows Git Bash 执行：ShkmCode（Rust 重写版 v3）APK 打包（无 classes.dex）。
# 复用仓库原有资源 app/src/main/res、资产 app/src/main/assets、keystore 与包名 com.shkmcode.app。
# 版本号单一事实源：crates/shkmcode-core/src/identity.rs（VERSION_NAME / VERSION_CODE）。
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SDK="${ANDROID_SDK_ROOT:-E:/Android/Sdk}"
BT="$SDK/build-tools/35.0.1"
PLATFORM_JAR="$SDK/platforms/android-36/android.jar"
MANIFEST="$ROOT/native/AndroidManifest.xml"
RES_DIR="$ROOT/app/src/main/res"
ASSETS_DIR="$ROOT/app/src/main/assets"
SO="$ROOT/build/rust-jniLibs/arm64-v8a/libshkmcode.so"
X86SO="$ROOT/build/rust-jniLibs/x86_64/libshkmcode.so"
WORK="$ROOT/build/rust-apk"
OUT_DIR="$ROOT/build/rust-outputs"

# 1) 从 identity.rs 读取版本号（唯一事实源）
IDENTITY="$ROOT/crates/shkmcode-core/src/identity.rs"
VERSION_NAME="$(grep -oE 'VERSION_NAME: &str = "[^"]+"' "$IDENTITY" | sed -E 's/.*"([^"]+)"/\1/')"
VERSION_CODE="$(grep -oE 'VERSION_CODE: u32 = [0-9]+' "$IDENTITY" | grep -oE '[0-9]+$')"
if [ -z "$VERSION_NAME" ] || [ -z "$VERSION_CODE" ]; then
  echo "无法从 $IDENTITY 解析版本号" >&2
  exit 1
fi
APK_NAME="ShkmCode-v${VERSION_NAME}-release.apk"
echo "== ShkmCode Rust v${VERSION_NAME} (versionCode ${VERSION_CODE}) =="

if [ ! -f "$SO" ]; then
  echo "缺少 $SO —— 请先在 WSL 里运行 scripts/rust-build-android.sh" >&2
  exit 1
fi

rm -rf "$WORK"
mkdir -p "$WORK" "$OUT_DIR"

# 2) 编译原 ShkmCode 资源（图标 / 字符串 / 主题等全部资源）
"$BT/aapt2.exe" compile --dir "$(cygpath -w "$RES_DIR")" -o "$(cygpath -w "$WORK/res.zip")"

# 3) 准备资产：app/src/main/assets + docs-site/docs 的 Markdown 复制到 assets/docs
#    （与 Gradle 的 syncAiDocs 一致：同一份用户文档随 APK 打包）
STAGE="$WORK/assets"
python - "$ASSETS_DIR" "$STAGE" "$ROOT/docs-site/docs" <<'PY2'
import os, shutil, sys
src, dst, docs = sys.argv[1], sys.argv[2], sys.argv[3]
if os.path.exists(dst):
    shutil.rmtree(dst)
shutil.copytree(src, dst)
target = os.path.join(dst, "docs")
for root, _dirs, files in os.walk(docs):
    for name in files:
        if not name.endswith(".md") or name == "index.md":
            continue
        rel = os.path.relpath(os.path.join(root, name), docs)
        out = os.path.join(target, rel)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        shutil.copy2(os.path.join(root, name), out)
print("staged assets with docs")
PY2

# 4) 链接资源 + manifest（版本号由 identity.rs 注入，避免多处版本漂移）
"$BT/aapt2.exe" link -o "$(cygpath -w "$WORK/base.apk")" \
  -I "$(cygpath -w "$PLATFORM_JAR")" \
  --manifest "$(cygpath -w "$MANIFEST")" \
  --version-code "$VERSION_CODE" --version-name "$VERSION_NAME" \
  -A "$(cygpath -w "$STAGE")" \
  "$(cygpath -w "$WORK/res.zip")"

# 5) 加入 native 库（STORED 不压缩；ELF 已由 16KB max-page-size 链接）
LIBS=("$(cygpath -w "$SO")")
if [ -f "$X86SO" ]; then
  LIBS+=("$(cygpath -w "$X86SO")")
fi
python - "$(cygpath -w "$WORK/base.apk")" "${LIBS[@]}" <<'PY'
import sys, zipfile
apk = sys.argv[1]
libs = sys.argv[2:]
with zipfile.ZipFile(apk, "a", compression=zipfile.ZIP_STORED) as z:
    for path in libs:
        abi = path.replace("\\", "/").rsplit("/", 2)[-2]
        arc = f"lib/{abi}/libshkmcode.so"
        z.write(path, arc, compress_type=zipfile.ZIP_STORED)
        print("added", arc)
PY

# 6) 对齐：-P 16 让未压缩 .so 按 16KB 页对齐（Android 15+ 16KB 页设备）
"$BT/zipalign.exe" -f -P 16 4 "$(cygpath -w "$WORK/base.apk")" "$(cygpath -w "$WORK/aligned.apk")"

# 7) 签名：复用现有 ShkmCode release keystore；口令从 keystore.properties 读入环境变量，
#    以 apksigner 的 env: 方式传递，不出现在命令行参数 / 进程列表里。
PROPS="$ROOT/app/keystore.properties"
KS_DIR="$ROOT/app"
store_file="$(grep '^storeFile=' "$PROPS" | cut -d= -f2- | tr -d '\r')"
key_alias="$(grep '^keyAlias=' "$PROPS" | cut -d= -f2- | tr -d '\r')"
store_pass="$(grep '^storePassword=' "$PROPS" | cut -d= -f2- | tr -d '\r')"
key_pass="$(grep '^keyPassword=' "$PROPS" | cut -d= -f2- | tr -d '\r')"
KS_WIN="$(cygpath -w "$KS_DIR/$store_file")"
export SHKMCODE_KS_PASS="$store_pass"
export SHKMCODE_KEY_PASS="$key_pass"

"$BT/apksigner.bat" sign \
  --ks "$KS_WIN" --ks-key-alias "$key_alias" \
  --ks-pass env:SHKMCODE_KS_PASS --key-pass env:SHKMCODE_KEY_PASS \
  --out "$(cygpath -w "$OUT_DIR/$APK_NAME")" \
  "$(cygpath -w "$WORK/aligned.apk")"
unset SHKMCODE_KS_PASS SHKMCODE_KEY_PASS

echo "=== verify ==="
"$BT/apksigner.bat" verify --print-certs "$(cygpath -w "$OUT_DIR/$APK_NAME")" | grep -E 'Signer #1 certificate DN|SHA-256 digest' || true
echo "=== badging ==="
"$BT/aapt2.exe" dump badging "$(cygpath -w "$OUT_DIR/$APK_NAME")" | grep -E "^package:|sdkVersion|targetSdkVersion" || true
ls -lh "$OUT_DIR/$APK_NAME" "$OUT_DIR/$APK_NAME.idsig" 2>/dev/null || ls -lh "$OUT_DIR/$APK_NAME"
