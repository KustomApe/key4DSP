//! `KeyC4ster --snapshot <dir>`：画面収録の許可なしで見た目を確認するため、描画結果を PNG に書き出す

use std::time::{Duration, Instant};

use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSBitmapImageFileType, NSResponder, NSView};
use objc2_foundation::{NSDictionary, NSObject, NSPoint, NSRect, NSSize, NSString};

use crate::draw;
use crate::model::Model;
use crate::settings::Settings;

define_class!(
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KCSnapshotView"]
    struct SnapshotView;

    impl SnapshotView {
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            let b = self.bounds();
            draw::backdrop(b);
            crate::app::draw_overlay(b);
        }
    }
);

pub fn save_png(view: &NSView, path: &str) {
    let bounds = view.bounds();
    let Some(rep) = view.bitmapImageRepForCachingDisplayInRect(bounds) else {
        return;
    };
    view.cacheDisplayInRect_toBitmapImageRep(bounds, &rep);
    let data = unsafe {
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    };
    if let Some(data) = data {
        data.writeToFile_atomically(&NSString::from_str(path), true);
        println!("{path}");
    }
}

fn overlay(mtm: MainThreadMarker, s: &Settings, model: Model, path: &str) {
    crate::app::set_state(s.clone(), model);
    let (w, h) = s.window_size();
    let view = SnapshotView::alloc(mtm).set_ivars(());
    let view: Retained<SnapshotView> = unsafe {
        msg_send![super(view), initWithFrame: NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(w, h))]
    };
    save_png(&view, path);
}

pub fn run(mtm: MainThreadMarker, dir: &str) {
    let past = Instant::now() - Duration::from_secs(1);
    let s = Settings::default();

    let mut typing = Model::default();
    typing.push("⌘⇧K", true, past);
    typing.push("hello␣world↩", false, past);
    typing.push("⌃⌥←", true, past);
    typing.held_modifiers = "⌘".into();
    overlay(mtm, &s, typing.clone(), &format!("{dir}/overlay.png"));

    let mut long = Model::default();
    long.push(
        &"the quick brown fox jumps over the lazy dog ".repeat(2),
        false,
        past,
    );
    let left = Settings {
        text_align: crate::settings::TextAlign::Leading,
        font_name: crate::settings::MONO_FONT.into(),
        ..s.clone()
    };
    overlay(mtm, &left, long, &format!("{dir}/overlay-long-left.png"));

    let hover = Model {
        hovering: true,
        ..Model::default()
    };
    overlay(mtm, &s, hover, &format!("{dir}/overlay-hover.png"));

    let clear = Settings {
        background_opacity: 0.0,
        font_size: 48.0,
        box_height: 200.0,
        ..s.clone()
    };
    overlay(
        mtm,
        &clear,
        typing,
        &format!("{dir}/overlay-transparent.png"),
    );

    crate::app::set_state(s, Model::default());
}
