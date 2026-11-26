#!/usr/bin/env bash
set -euo pipefail

# 这一段只在 macOS 上构建，并把产物放入被忽略的 private 目录。
# Build only on macOS and keep artifacts in the ignored private directory.
if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "macOS build requires Darwin" >&2
  exit 1
fi
repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"
cargo build --release --locked --target-dir private/target --bin Codex-Pro-Launcher

# 这一段制作不覆盖官方 ChatGPT 的独立启动器应用包。
# Package an independent launcher app without modifying the official ChatGPT app.
bundle_root="$repo_root/private/build/macos/Codex-Pro-Launcher.app"
version="$(node -p "require('./package.json').version")"
mkdir -p "$bundle_root/Contents/MacOS"
cp private/target/release/Codex-Pro-Launcher "$bundle_root/Contents/MacOS/Codex-Pro-Launcher"
cat > "$bundle_root/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Codex-Pro-Launcher</string>
  <key>CFBundleDisplayName</key><string>Codex-Pro-Launcher</string>
  <key>CFBundleIdentifier</key><string>dev.codexpro.launcher</string>
  <key>CFBundleExecutable</key><string>Codex-Pro-Launcher</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>${version}</string>
</dict></plist>
PLIST

# 这一段验证内嵌模块可生成，再输出可双击的本地应用路径。
# Verify embedded modules before reporting the local double-clickable app path.
"$bundle_root/Contents/MacOS/Codex-Pro-Launcher" --rust-self-test
echo "$bundle_root"
