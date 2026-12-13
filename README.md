# key4DSP

入力中のキーを画面上に表示する macOS メニューバー常駐アプリです（KeyCastr のようなキーキャスター）。
画面収録・プレゼン・ライブコーディングで、押したキーやショートカットを見せるのに使えます。

## 機能
- 通常の入力は 1 つのボックスにまとめて表示（`hello␣world↩`）
- ショートカットは別のボックスで表示（`⌘⇧K`, `⌃⌥←` など）
- 押している最中の修飾キーを表示
- 特殊キーを記号で表示（↩ ⇥ ⌫ ⎋ ←→↑↓ 英数 かな F1〜F20）
- ボックスは横幅固定。長い入力は先頭を省略して最新の入力を表示
- **ドラッグで移動・サイズ変更**（ショートカット不要）：ボックスにマウスを乗せると枠が表示され、内側のドラッグで移動、端や角のドラッグで横幅・高さを変更できる（位置とサイズは保存）。ボックスの外はクリックが下のウインドウへ通る
- ボックスの下を操作したいときは、メニューの「位置をロック」でボックス上もクリックを透過
- 背景は透過（不透明度 0〜100%）。文字に影をつけて読みやすく

### 設定（メニューバーの ⌨ › 設定… / ⌘,）
- 文字：フォント（インストール済みの全フォント）、太さ、サイズ、文字色、影、文字揃え
- ボックス：横幅、高さ、行の余白、背景色、背景の不透明度
- 表示：表示時間、表示するキー（全部／ショートカットのみ）、押している修飾キーの表示

メニューの「ボックスの枠を常に表示」をオンにすると、ボックスの範囲が常に見えます。「位置をリセット」で 6 か所のプリセット位置に戻せます。

## インストール（Homebrew）
```sh
brew tap kustomape/tap git@github.com:KustomApe/homebrew-tap.git
brew trust kustomape/tap
brew install --cask key4dsp
```
tap（`KustomApe/homebrew-tap`）は private なので、GitHub に SSH でアクセスできる必要があります。
アップデートは `brew upgrade --cask key4dsp`、削除は `brew uninstall --cask key4dsp`（設定も消すなら `--zap`）。

旧名 **KeyC4ster**（cask `keyc4ster`）から改名しました。`brew upgrade` で key4dsp に移行し、設定はそのまま引き継がれます。バンドル ID が変わったため、入力監視の許可だけはもう一度必要です。

必要なもの：macOS 13 以降（Apple silicon / Intel のユニバーサル版）

## ソースからビルド
Rust（1.88 以降）で書かれています。AppKit などの macOS API は [objc2](https://github.com/madsmtm/objc2) 経由で直接呼び出しています。
```sh
./scripts/bundle.sh              # build/key4DSP.app と dist/*.zip を作成
./scripts/bundle.sh --universal  # Apple silicon + Intel のユニバーサル版
open build/key4DSP.app
cargo test                       # キー表示・履歴・設定のロジックのテスト
```
`build/key4DSP.app/Contents/MacOS/key4DSP --snapshot <dir>` で、オーバーレイの描画結果を PNG に書き出せます（画面収録の許可なしで見た目を確認する用）。

## リリース
1. `Cargo.toml` の `version` を上げてコミットし、`v<version>` タグを push する
2. GitHub Actions（`.github/workflows/release.yml`）がユニバーサル版を ZIP にしてリリースに載せる
3. リポジトリのシークレット `TAP_TOKEN`（`KustomApe/homebrew-tap` に書き込める token）があれば cask も自動で更新する。ない場合は手元で `./scripts/update-tap.sh <version>` を実行する

cask の元は `packaging/homebrew/Casks/key4dsp.rb` です（tap 側ではなくこちらを編集）。
Developer ID の署名・公証はしていない（アドホック署名）ため、cask のインストール後処理で検疫属性を外しています。

## 権限
初回起動時に **入力監視** の許可を求められます。
「システム設定 › プライバシーとセキュリティ › 入力監視」で key4DSP をオンにしてください。
許可すると自動で監視が始まります（始まらない場合はアプリを再起動）。

※ アドホック署名のため、再ビルドやアップデートで許可が外れることがあります。その場合は一覧から一度削除して、もう一度許可してください。
※ パスワード入力欄（セキュア入力）では macOS の仕様によりキーは表示されません。
