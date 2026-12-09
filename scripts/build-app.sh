#!/usr/bin/env bash
# KeyC4ster.app をビルドして build/ に出力する
set -euo pipefail
cd "$(dirname "$0")/.."

swift build -c release
BIN="$(swift build -c release --show-bin-path)/KeyC4ster"

APP="build/KeyC4ster.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/KeyC4ster"
cp Resources/Info.plist "$APP/Contents/Info.plist"

# アドホック署名（入力監視の許可に署名が必要）
codesign --force --sign - "$APP"

echo "✅ $APP を作成しました"
echo "   起動: open $APP"
