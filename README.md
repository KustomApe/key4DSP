<div align="center">
    <img src="./packaging/icon/icon.png" alt="key4DSP icon" width="112" height="112">
    <h1>key4DSP</h1>
    <p><strong>入力中のキーを画面に表示する macOS 向けのキーキャスター。Rust 製。</strong></p>
    <p>
        <a href="./docs/guide.md">使い方</a> ·
        <a href="https://github.com/KustomApe/key4DSP/releases/latest">ダウンロード</a> ·
        <a href="./docs/development.md">開発</a> ·
        <a href="./docs/releasing.md">リリース</a>
    </p>
</div>

<p align="center">
    <img src="./docs/images/overlay.png" alt="key4DSP のオーバーレイ: 入力した文字とショートカットをボックスに表示" width="720">
</p>

## できること

- **キー入力の表示**: 通常の入力は 1 つのボックスにまとめて表示 (`hello␣world↩`)。長い入力は先頭を省略して最新の入力を表示。
- **ショートカット**: `⌘⇧K` や `⌃⌥←` などは別のボックスで表示。押している最中の修飾キーも表示。
- **特殊キー**: ↩ ⇥ ⌫ ⎋ ←→↑↓、英数・かな、F1〜F20 を記号で表示。
- **ドラッグで配置**: ボックスにマウスを乗せると枠が表示され、ドラッグで移動、端や角のドラッグで横幅・高さを変更 (位置とサイズは保存)。ボックスの外のクリックは下のウインドウへ通ります。
- **見た目の調整**: フォント・太さ・サイズ・文字色・影・文字揃え、ボックスの大きさ・行の余白・背景色・不透明度 (0〜100%)、表示時間。
- **表示の切り替え**: すべてのキーかショートカットのみ、一時停止、位置のロック (ボックス上もクリックを透過)、6 か所のプリセット位置。

画面収録・プレゼン・ライブコーディングで、押したキーやショートカットを見せるのに使えます。起動するとメニューバーに常駐します。

## インストール

```sh
brew tap kustomape/tap git@github.com:KustomApe/homebrew-tap.git
brew trust kustomape/tap
brew install --cask key4dsp
```

macOS 13 Ventura 以降 (Apple silicon / Intel のユニバーサル版) が必要です。[最新リリース](https://github.com/KustomApe/key4DSP/releases/latest)の ZIP からも入れられます。アップデートは `brew upgrade --cask key4dsp`、削除は `brew uninstall --cask key4dsp` (設定も消すなら `--zap`)。

> tap (`KustomApe/homebrew-tap`) が private のため、GitHub に SSH で接続できる環境が必要です。初回起動時に **システム設定 › プライバシーとセキュリティ › 入力監視** で key4DSP をオンにしてください。アドホック署名のため、アップデート後は許可し直しが必要になることがあります ([使い方](./docs/guide.md#権限))。旧名 KeyC4ster からは `brew upgrade` でそのまま移行できます。

## ソースから

```sh
cargo run --release                                   # 実行
cargo test                                            # テスト
scripts/bundle.sh                                     # build/key4DSP.app と dist/*.zip を作成
build/key4DSP.app/Contents/MacOS/key4DSP --snapshot out/   # オーバーレイを描画して PNG に書き出す
```

構成は [screenC4](https://github.com/KustomApe/screenC4) にならい、src/ にモジュールごとのソース、packaging/ に Info.plist と Homebrew の Cask、scripts/ にビルド用のスクリプトを置いています。詳しくは [開発](./docs/development.md) を参照してください。
