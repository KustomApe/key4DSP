cask "keyc4ster" do
  version "__VERSION__"
  sha256 "__SHA256__"

  url "https://github.com/KustomApe/keyc4ster/releases/download/v#{version}/KeyC4ster-#{version}-macos.zip"
  name "KeyC4ster"
  desc "Menu bar keystroke visualizer for screen recordings and presentations"
  homepage "https://github.com/KustomApe/keyc4ster"

  livecheck do
    url :url
    strategy :github_latest
  end

  depends_on macos: :ventura

  app "KeyC4ster.app"

  # Developer ID で署名・公証していない（アドホック署名の）ため、検疫属性を外して起動できるようにする
  postflight_steps do
    run "/usr/bin/xattr",
        args:           ["-dr", "com.apple.quarantine", "{{appdir}}/KeyC4ster.app"],
        writable_paths: ["KeyC4ster.app"],
        writable_base:  :appdir
  end

  uninstall quit: "local.keyc4ster.KeyC4ster"

  zap trash: "~/Library/Preferences/local.keyc4ster.KeyC4ster.plist"

  caveats <<~EOS
    初回起動時に「入力監視」の許可が必要です:
      システム設定 › プライバシーとセキュリティ › 入力監視 で KeyC4ster をオン
    アップデート後に表示されなくなったら、一覧から一度削除して許可し直してください。
  EOS
end
