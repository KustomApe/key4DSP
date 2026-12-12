#!/usr/bin/env bash
# Homebrew tap (KustomApe/homebrew-tap) の cask を、公開済みリリースに合わせて更新する
#   ./scripts/update-tap.sh 0.1.0
# 認証は gh の設定（GH_TOKEN があればそれ）を使う
set -euo pipefail
cd "$(dirname "$0")/.."

VERSION="${1:?usage: update-tap.sh <version>}"
TAP_REPO="${TAP_REPO:-KustomApe/homebrew-tap}"
ASSET="KeyC4ster-$VERSION-macos.zip"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# 公開されたファイルそのもののチェックサムを使う
gh release download "v$VERSION" --repo KustomApe/keyc4ster --pattern "$ASSET" --dir "$WORK"
SHA256="$(shasum -a 256 "$WORK/$ASSET" | cut -d' ' -f1)"

gh repo clone "$TAP_REPO" "$WORK/tap" -- --depth 1 --quiet
mkdir -p "$WORK/tap/Casks"
sed -e "s/__VERSION__/$VERSION/" -e "s/__SHA256__/$SHA256/" \
    packaging/homebrew/Casks/keyc4ster.rb > "$WORK/tap/Casks/keyc4ster.rb"

cd "$WORK/tap"
if git diff --quiet && git diff --cached --quiet && [[ -z "$(git status --porcelain)" ]]; then
    echo "cask is already up to date"
    exit 0
fi
git add Casks/keyc4ster.rb
git -c user.name="github-actions[bot]" -c user.email="41898282+github-actions[bot]@users.noreply.github.com" \
    commit --quiet -m "keyc4ster $VERSION"
git push --quiet
echo "✅ $TAP_REPO: keyc4ster $VERSION ($SHA256)"
