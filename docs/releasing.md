# Releasing

1. Bump `version` in `Cargo.toml`, run `cargo check` to update `Cargo.lock`, and merge to `master`.
2. Push a tag `v<version>` (for example `git tag v0.3.0 && git push origin v0.3.0`).
3. `.github/workflows/release.yml` checks the tag against `Cargo.toml`, runs the tests, builds the universal app with `scripts/bundle.sh --universal`, and creates the GitHub release with `key4DSP-<version>-macos.zip`. When the `TAP_TOKEN` secret is set, it then updates the Homebrew tap.

If the tap wasn't updated (no `TAP_TOKEN`), run it by hand once the release is published:

```sh
scripts/update-tap.sh 0.3.0
```

## Homebrew

`packaging/homebrew/Casks/key4dsp.rb` is the template for the cask in [`KustomApe/homebrew-tap`](https://github.com/KustomApe/homebrew-tap); edit it here, not in the tap. `scripts/update-tap.sh <version>` downloads the published ZIP, fills in the version and its SHA-256, and commits `Casks/key4dsp.rb` to the tap, leaving it alone when it is already current.

To let the release workflow do this, create a fine-grained token with **Contents: read and write** on the tap only and store it as the secret `TAP_TOKEN` in this repository.

Users install with `brew install --cask key4dsp` after tapping `kustomape/tap` and update with `brew upgrade --cask key4dsp`. The tap is private, so tapping needs SSH access to GitHub.

## Signing

Releases are signed ad hoc. The cask removes the quarantine flag on install; a ZIP downloaded by hand needs `xattr -dr com.apple.quarantine /Applications/key4DSP.app` before Gatekeeper opens it. Because the signature changes with every build, macOS may ask for Input Monitoring again after an update. To sign with a Developer ID, run `scripts/bundle.sh` with `CODESIGN_IDENTITY="Developer ID Application: …"`; notarisation isn't automated.
