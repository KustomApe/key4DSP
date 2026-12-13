#!/usr/bin/env bash
# key4DSP.app をビルドして build/ に、配布用 ZIP を dist/ に出力する
#   ./scripts/bundle.sh             … このマシンのアーキテクチャ向け
#   ./scripts/bundle.sh --universal … Apple silicon + Intel のユニバーサルバイナリ
# CODESIGN_IDENTITY を指定するとその証明書で署名する（未指定ならアドホック署名）
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
export MACOSX_DEPLOYMENT_TARGET=13.0

if [[ "${1:-}" == "--universal" ]]; then
    TARGETS=(aarch64-apple-darwin x86_64-apple-darwin)
else
    TARGETS=("$(rustc -vV | sed -n 's/^host: //p')")
fi

BINS=()
for target in "${TARGETS[@]}"; do
    cargo build --release --locked --target "$target"
    BINS+=("target/$target/release/key4DSP")
done

APP="build/key4DSP.app"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
lipo -create "${BINS[@]}" -output "$APP/Contents/MacOS/key4DSP"
sed "s/__VERSION__/$VERSION/g" packaging/Info.plist > "$APP/Contents/Info.plist"
cp packaging/icon/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"

# 入力監視の許可には署名が必要
codesign --force --options runtime --timestamp=none --sign "${CODESIGN_IDENTITY:--}" "$APP"

mkdir -p dist
ZIP="dist/key4DSP-$VERSION-macos.zip"
rm -f "$ZIP"
ditto -c -k --sequesterRsrc --keepParent "$APP" "$ZIP"
shasum -a 256 "$ZIP" | tee "$ZIP.sha256"

echo "✅ $APP ($(lipo -archs "$APP/Contents/MacOS/key4DSP"))"
echo "✅ $ZIP"
