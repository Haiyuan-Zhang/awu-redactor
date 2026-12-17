#!/usr/bin/env bash
# Build a macOS .app bundle + .dmg for 阿悟文件脱敏工具 from already-built release binaries.
# Usage: scripts/package-macos.sh <version> <arm64|x64>
set -euo pipefail

VERSION="${1:?usage: package-macos.sh <version> <arm64|x64> [target-triple]}"
ARCH="${2:?usage: package-macos.sh <version> <arm64|x64> [target-triple]}"
TARGET="${3:-}"
VERSION="${VERSION#v}"
case "$ARCH" in
  arm64|x64) ;;
  *) echo "unsupported arch: $ARCH (expected arm64 or x64)" >&2; exit 1 ;;
esac

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [ -n "$TARGET" ]; then
  BIN_DIR="${CARGO_TARGET_DIR:-$ROOT/target}/$TARGET/release"
else
  BIN_DIR="${CARGO_TARGET_DIR:-$ROOT/target}/release"
fi
GUI_BIN="$BIN_DIR/awu-redactor-gui"
CLI_BIN="$BIN_DIR/awu-redactor"
for bin in "$GUI_BIN" "$CLI_BIN"; do
  if [ ! -f "$bin" ]; then
    echo "missing release binary: $bin" >&2
    exit 1
  fi
done

DIST="$ROOT/dist"
STAGE="$DIST/macos-stage"
APP="$STAGE/阿悟文件脱敏工具.app"
rm -rf "$STAGE"
rm -f "$DIST/AwuRedactor-${VERSION}-macos-${ARCH}.dmg"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"

cp "$GUI_BIN" "$APP/Contents/MacOS/AwuRedactor"
cp "$CLI_BIN" "$APP/Contents/MacOS/awu-redactor"
chmod +x "$APP/Contents/MacOS/AwuRedactor" "$APP/Contents/MacOS/awu-redactor"
cp "$ROOT/LICENSE" "$ROOT/NOTICE" "$APP/Contents/Resources/"
printf 'APPL????' > "$APP/Contents/PkgInfo"

cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key><string>zh_CN</string>
  <key>CFBundleDisplayName</key><string>阿悟文件脱敏工具</string>
  <key>CFBundleName</key><string>阿悟文件脱敏工具</string>
  <key>CFBundleExecutable</key><string>AwuRedactor</string>
  <key>CFBundleIdentifier</key><string>com.awooa.awu-redactor</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${VERSION}</string>
  <key>CFBundleVersion</key><string>${VERSION}</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSHumanReadableCopyright</key><string>Copyright © 2026 成都悟啊科技有限公司 · MIT License</string>
</dict>
</plist>
PLIST

# Ad-hoc signature so Apple Silicon can launch the unsigned build.
codesign --force --deep --sign - "$APP" >/dev/null 2>&1 || codesign --force --deep --sign - "$APP"

cat > "$STAGE/使用说明.txt" <<NOTES
阿悟文件脱敏工具 ${VERSION}（macOS ${ARCH}）

1. 将「阿悟文件脱敏工具.app」拖入「应用程序」目录。
2. 本安装包未做 Apple Developer ID 签名与公证，首次打开若提示无法验证开发者：
   右键点击 App → 打开；或在终端执行：
   xattr -dr com.apple.quarantine "/Applications/阿悟文件脱敏工具.app"
3. 图形界面：双击「阿悟文件脱敏工具」。
4. 命令行工具位于：
   /Applications/阿悟文件脱敏工具.app/Contents/MacOS/awu-redactor
   可与 GUI 共用同一份 JSON 配置文件（--config 文件路径），输出逐字节一致。
5. 所有处理完全离线，原文件不会被修改。
NOTES

ln -s /Applications "$STAGE/Applications"
hdiutil create -volname "阿悟文件脱敏工具" -srcfolder "$STAGE" -ov -format UDZO \
  "$DIST/AwuRedactor-${VERSION}-macos-${ARCH}.dmg" >/dev/null
rm -rf "$STAGE"
echo "created $DIST/AwuRedactor-${VERSION}-macos-${ARCH}.dmg"
