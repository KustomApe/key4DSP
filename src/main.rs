//! KeyC4ster: 入力中のキーを画面上に表示する macOS メニューバー常駐アプリ

mod app;
mod defaults;
mod draw;
mod format;
mod model;
mod monitor;
mod overlay;
mod settings;
mod settings_window;
mod snapshot;

fn main() {
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("KeyC4ster {}", env!("CARGO_PKG_VERSION"));
        return;
    }
    app::run();
}
