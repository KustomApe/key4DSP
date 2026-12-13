#!/usr/bin/env bash
# packaging/icon/AppIcon.svg から packaging/icon/AppIcon.icns と README 用の icon.png を作る
# 必要なもの：rsvg-convert（brew install librsvg）。アイコンを変えたときだけ実行し、.icns もコミットする
set -euo pipefail
cd "$(dirname "$0")/.."

SVG="packaging/icon/AppIcon.svg"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
SET="$WORK/AppIcon.iconset"
mkdir -p "$SET"

# 縮小ではなく、サイズごとに SVG から描き直す
for size in 16 32 128 256 512; do
    rsvg-convert -w "$size" -h "$size" "$SVG" -o "$SET/icon_${size}x${size}.png"
    rsvg-convert -w $((size * 2)) -h $((size * 2)) "$SVG" -o "$SET/icon_${size}x${size}@2x.png"
done
iconutil -c icns "$SET" -o packaging/icon/AppIcon.icns
cp "$SET/icon_128x128@2x.png" packaging/icon/icon.png   # README で 112px 表示（Retina 用に 256px）
echo "✅ packaging/icon/AppIcon.icns, packaging/icon/icon.png"
