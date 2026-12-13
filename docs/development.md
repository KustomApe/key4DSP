# Development

Building needs a Mac with macOS 13 or later and Rust 1.88 or newer. The scripts in `scripts/` are plain Bash.

```sh
cargo run --release                   # start the menu bar app
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked                   # key formatting, the input history, settings and layout
scripts/bundle.sh                     # build/key4DSP.app and dist/key4DSP-<version>-macos.zip, ad-hoc signed
scripts/bundle.sh --universal         # the same for Apple silicon + Intel
scripts/make-icon.sh                  # packaging/icon/AppIcon.svg → AppIcon.icns (needs rsvg-convert; commit the .icns)
```

CI (`.github/workflows/ci.yml`) runs the format, clippy and test steps on every pull request and on `master`.

Run the bundled app (`open build/key4DSP.app`) when you test key monitoring: macOS grants Input Monitoring to the app, and the bundle keeps its identity across rebuilds.

## Debug options

| Option | What it does |
| --- | --- |
| `--snapshot <dir>` | Draws the overlay with sample input and writes `overlay.png`, `overlay-long-left.png`, `overlay-hover.png` and `overlay-transparent.png` to `<dir>`, without the Input Monitoring permission. The README screenshot `docs/images/overlay.png` comes from here |
| `--settings` | Opens the settings window at launch |

## Architecture

The app is a single binary that calls AppKit and Core Graphics through [objc2](https://github.com/madsmtm/objc2).

| Location | What belongs here |
| --- | --- |
| `src/main.rs` | Startup |
| `src/app.rs` | The menu bar item and its menu; wires the overlay, settings and key monitor together |
| `src/monitor.rs` | System-wide key monitoring with a listen-only `CGEventTap` |
| `src/format.rs` | Key codes and modifiers to display strings (no AppKit) |
| `src/model.rs` | The history of keys on screen (no AppKit) |
| `src/overlay.rs` | The always-on-top transparent window (the box), dragging and resizing |
| `src/draw.rs` | Drawing the overlay and the settings preview |
| `src/settings.rs` | Setting values and layout calculations |
| `src/defaults.rs` | Loading and saving settings in `NSUserDefaults` |
| `src/settings_window.rs` | The settings window |
| `src/snapshot.rs` | `--snapshot` |

Keep key formatting, history and layout in the AppKit-free modules with unit tests.

## Compatibility

Settings use the same `NSUserDefaults` keys as the earlier Swift version and KeyC4ster, so existing preferences carry over.
