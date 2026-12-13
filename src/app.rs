//! アプリ全体：メニューバー、オーバーレイ、設定、キー監視をつなぐ

use std::cell::{OnceCell, RefCell};
use std::ptr::NonNull;
use std::time::{Duration, Instant};

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate, NSEvent, NSEventMask,
    NSImage, NSMenu, NSMenuDelegate, NSMenuItem, NSStatusBar, NSStatusItem, NSWorkspace,
};
use objc2_foundation::{
    NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString, NSTimer, NSURL,
};

use crate::model::Model;
use crate::monitor::{self, KeyEvent};
use crate::overlay::OverlayPanel;
use crate::settings::{self, Choice, DisplayMode, OverlayPosition, Settings};
use crate::settings_window::{self, SettingsUi};
use crate::{defaults, draw, format};

struct State {
    settings: Settings,
    model: Model,
}

struct Ui {
    controller: Retained<Controller>,
    panel: Retained<OverlayPanel>,
    _status_item: Retained<NSStatusItem>,
    _mouse_monitors: Vec<Retained<AnyObject>>,
    settings_ui: RefCell<Option<SettingsUi>>,
    animation_timer: RefCell<Option<Retained<NSTimer>>>,
    retry_timer: RefCell<Option<Retained<NSTimer>>>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State { settings: Settings::default(), model: Model::default() });
    static UI: OnceCell<Ui> = const { OnceCell::new() };
}

// 注意：AppKit を呼ぶ間は STATE を借りたままにしない（描画が同期的に呼ばれて二重借用になるため）

pub fn settings() -> Settings {
    STATE.with_borrow(|s| s.settings.clone())
}

fn with_model<R>(f: impl FnOnce(&mut Model) -> R) -> R {
    STATE.with_borrow_mut(|s| f(&mut s.model))
}

fn with_ui(f: impl FnOnce(&Ui)) {
    UI.with(|ui| {
        if let Some(ui) = ui.get() {
            f(ui);
        }
    });
}

pub fn set_state(settings: Settings, model: Model) {
    STATE.with_borrow_mut(|s| *s = State { settings, model });
}

pub fn draw_overlay(bounds: NSRect) {
    STATE.with_borrow(|s| draw::overlay(bounds, &s.settings, &s.model, Instant::now()));
}

fn redraw() {
    with_ui(|ui| ui.panel.redraw());
}

pub fn push(text: &str, is_combo: bool) {
    with_model(|m| m.push(text, is_combo, Instant::now()));
    redraw();
    start_animation();
}

/// 設定を変更して保存し、画面に反映する
fn update_settings(f: impl FnOnce(&mut Settings)) {
    let new = STATE.with_borrow_mut(|s| {
        f(&mut s.settings);
        s.settings.clone()
    });
    defaults::save(&new);
    apply_settings(&new);
}

fn apply_settings(s: &Settings) {
    with_ui(|ui| {
        let (w, h) = s.window_size();
        ui.panel.resize_to(NSSize::new(w, h));
        ui.panel.set_locked(s.locked);
        ui.panel
            .set_min_size(NSSize::new(settings::MIN_BOX_WIDTH, s.min_box_height()));
        ui.panel.redraw();
        if let Some(sui) = ui.settings_ui.borrow().as_ref() {
            sui.sync(s);
        }
    });
}

pub fn overlay_hover_changed(hovering: bool) {
    with_model(|m| m.set_hovering(hovering, Instant::now()));
    redraw();
}

pub fn overlay_resized(size: NSSize) {
    update_settings(|s| {
        s.box_width = size.width;
        s.box_height = size.height;
    });
}

pub fn overlay_drag_ended(frame: NSRect) {
    update_settings(|s| s.origin = Some((frame.origin.x, frame.origin.y)));
}

// MARK: - アニメーションと表示時間

fn start_animation() {
    with_ui(|ui| {
        let mut timer = ui.animation_timer.borrow_mut();
        if timer.is_none() {
            *timer = Some(repeating_timer(1.0 / 60.0, &ui.controller, sel!(animate:)));
        }
    });
}

fn repeating_timer(interval: f64, target: &Controller, action: Sel) -> Retained<NSTimer> {
    unsafe {
        NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
            interval, target, action, None, true,
        )
    }
}

fn tick() {
    let (changed, animating) = STATE.with_borrow_mut(|s| {
        let now = Instant::now();
        let changed = s
            .model
            .tick(now, Duration::from_secs_f64(s.settings.duration));
        (changed, s.model.is_animating(now))
    });
    if changed {
        redraw();
    }
    if animating {
        start_animation();
    }
}

fn animate() {
    redraw();
    if !STATE.with_borrow(|s| s.model.is_animating(Instant::now())) {
        with_ui(|ui| {
            if let Some(t) = ui.animation_timer.borrow_mut().take() {
                t.invalidate();
            }
        });
    }
}

// MARK: - キー監視

fn handle_key(event: KeyEvent) {
    let s = settings();
    if s.paused {
        return;
    }
    match event {
        KeyEvent::KeyDown {
            is_repeat: true, ..
        } => with_model(|m| m.touch_last(Instant::now())),
        KeyEvent::KeyDown {
            key_code,
            flags,
            chars,
            ..
        } => {
            let show_all = s.display_mode == DisplayMode::All;
            if let Some(p) = format::classify(key_code, flags, chars.as_deref(), show_all) {
                push(&p.text, p.is_combo);
            }
        }
        KeyEvent::FlagsChanged { flags } => {
            if with_model(|m| m.set_held_modifiers(format::modifier_symbols(flags))) {
                redraw();
            }
        }
    }
}

fn start_monitor() {
    if !monitor::has_permission() {
        monitor::request_permission();
    }
    if monitor::start(handle_key) {
        push("KeyC4ster ⌨︎", true);
    } else {
        push("入力監視の許可が必要です", true);
        // 許可されるまで定期的に再試行
        with_ui(|ui| {
            *ui.retry_timer.borrow_mut() =
                Some(repeating_timer(2.0, &ui.controller, sel!(retryMonitor:)));
        });
    }
}

fn retry_monitor() {
    if monitor::start(handle_key) {
        with_ui(|ui| {
            if let Some(t) = ui.retry_timer.borrow_mut().take() {
                t.invalidate();
            }
        });
        push("KeyC4ster ⌨︎", true);
    }
}

// MARK: - 起動

fn did_finish_launching(controller: &Controller) {
    let mtm = MainThreadMarker::from(controller);
    let loaded = defaults::load();
    STATE.with_borrow_mut(|s| s.settings = loaded.clone());

    let (w, h) = loaded.window_size();
    let size = NSSize::new(w, h);
    let panel = OverlayPanel::new(mtm, size);
    match loaded.origin {
        Some((x, y)) if OverlayPanel::is_on_screen(mtm, NSRect::new(NSPoint::new(x, y), size)) => {
            panel.setFrame_display(NSRect::new(NSPoint::new(x, y), size), true);
        }
        _ => panel.place(mtm, OverlayPosition::BottomCenter, size),
    }
    panel.orderFrontRegardless();

    // マウス移動の監視（マウスイベントは入力監視の許可なしで取得できる）
    let mask = NSEventMask::MouseMoved | NSEventMask::LeftMouseUp;
    let mut mouse_monitors = Vec::new();
    let global = RcBlock::new(|_: NonNull<NSEvent>| with_ui(|ui| ui.panel.update_mouse_handling()));
    if let Some(m) = NSEvent::addGlobalMonitorForEventsMatchingMask_handler(mask, &global) {
        mouse_monitors.push(m);
    }
    let local = RcBlock::new(|e: NonNull<NSEvent>| -> *mut NSEvent {
        with_ui(|ui| ui.panel.update_mouse_handling());
        e.as_ptr()
    });
    if let Some(m) = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &local) }
    {
        mouse_monitors.push(m);
    }

    let status_item = NSStatusBar::systemStatusBar().statusItemWithLength(-1.0);
    if let Some(button) = status_item.button(mtm)
        && let Some(image) = NSImage::imageWithSystemSymbolName_accessibilityDescription(
            &NSString::from_str("keyboard"),
            Some(&NSString::from_str("KeyC4ster")),
        )
    {
        image.setTemplate(true);
        button.setImage(Some(&image));
    }
    let menu = NSMenu::new(mtm);
    menu.setDelegate(Some(ProtocolObject::from_ref(controller)));
    status_item.setMenu(Some(&menu));

    let ui = Ui {
        controller: controller.retain(),
        panel,
        _status_item: status_item,
        _mouse_monitors: mouse_monitors,
        settings_ui: RefCell::new(None),
        animation_timer: RefCell::new(None),
        retry_timer: RefCell::new(None),
    };
    UI.with(|cell| {
        let _ = cell.set(ui);
    });
    apply_settings(&loaded);

    // 表示時間の確認（0.1 秒ごと）
    let _ = repeating_timer(0.1, controller, sel!(tick:));
    start_monitor();
    if std::env::args().any(|a| a == "--settings") {
        open_settings(controller);
    }
}

// MARK: - メニュー

fn menu_item(
    title: &str,
    action: Option<Sel>,
    key: &str,
    target: &Controller,
) -> Retained<NSMenuItem> {
    let mtm = MainThreadMarker::from(target);
    let item = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &NSString::from_str(title),
            action,
            &NSString::from_str(key),
        )
    };
    if action.is_some() {
        unsafe { item.setTarget(Some(target)) };
    }
    item
}

fn submenu(
    title: &str,
    items: &[Retained<NSMenuItem>],
    target: &Controller,
) -> Retained<NSMenuItem> {
    let mtm = MainThreadMarker::from(target);
    let parent = menu_item(title, None, "", target);
    let sub = NSMenu::new(mtm);
    for item in items {
        sub.addItem(item);
    }
    parent.setSubmenu(Some(&sub));
    parent
}

fn rebuild_menu(menu: &NSMenu, c: &Controller) {
    let mtm = MainThreadMarker::from(c);
    let s = settings();
    menu.removeAllItems();
    let checked = |item: Retained<NSMenuItem>, on: bool| {
        item.setState(if on { 1 } else { 0 });
        item
    };

    menu.addItem(&menu_item(
        if s.paused {
            "表示を再開"
        } else {
            "一時停止"
        },
        Some(sel!(togglePause:)),
        "p",
        c,
    ));
    menu.addItem(&checked(
        menu_item(
            "ボックスの枠を常に表示",
            Some(sel!(toggleShowFrame:)),
            "",
            c,
        ),
        s.show_frame,
    ));
    menu.addItem(&checked(
        menu_item(
            "位置をロック（クリックを透過）",
            Some(sel!(toggleLocked:)),
            "",
            c,
        ),
        s.locked,
    ));
    let positions: Vec<_> = OverlayPosition::ALL
        .iter()
        .map(|p| {
            let item = menu_item(p.title(), Some(sel!(resetPosition:)), "", c);
            item.setTag(p.index() as isize);
            item
        })
        .collect();
    menu.addItem(&submenu("位置をリセット", &positions, c));
    let modes: Vec<_> = DisplayMode::ALL
        .iter()
        .map(|m| {
            let item = checked(
                menu_item(m.title(), Some(sel!(setDisplayMode:)), "", c),
                s.display_mode == *m,
            );
            item.setTag(m.index() as isize);
            item
        })
        .collect();
    menu.addItem(&submenu("表示するキー", &modes, c));
    menu.addItem(&menu_item("設定…", Some(sel!(openSettings:)), ",", c));

    menu.addItem(&NSMenuItem::separatorItem(mtm));
    let status = menu_item(
        if monitor::is_running() {
            "● 監視中"
        } else {
            "○ 入力監視の許可待ち"
        },
        None,
        "",
        c,
    );
    status.setEnabled(false);
    menu.addItem(&status);
    menu.addItem(&menu_item(
        "入力監視の設定を開く…",
        Some(sel!(openPrivacySettings:)),
        "",
        c,
    ));
    menu.addItem(&NSMenuItem::separatorItem(mtm));
    menu.addItem(&menu_item("KeyC4ster を終了", Some(sel!(quit:)), "q", c));
}

fn sender_tag(sender: Option<&AnyObject>) -> usize {
    sender
        .and_then(|s| s.downcast_ref::<NSMenuItem>())
        .map_or(0, |i| i.tag().max(0) as usize)
}

fn open_settings(c: &Controller) {
    let mtm = MainThreadMarker::from(c);
    with_ui(|ui| {
        let mut slot = ui.settings_ui.borrow_mut();
        let sui = slot.get_or_insert_with(|| settings_window::build(mtm, c));
        sui.sync(&settings());
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        sui.window.makeKeyAndOrderFront(None);
    });
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KCController"]
    pub struct Controller;

    unsafe impl NSObjectProtocol for Controller {}

    unsafe impl NSApplicationDelegate for Controller {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn application_did_finish_launching(&self, _notification: &NSNotification) {
            did_finish_launching(self);
        }
    }

    unsafe impl NSMenuDelegate for Controller {
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, menu: &NSMenu) {
            rebuild_menu(menu, self);
        }
    }

    impl Controller {
        #[unsafe(method(tick:))]
        fn tick(&self, _timer: Option<&AnyObject>) {
            tick();
        }

        #[unsafe(method(animate:))]
        fn animate(&self, _timer: Option<&AnyObject>) {
            animate();
        }

        #[unsafe(method(retryMonitor:))]
        fn retry_monitor(&self, _timer: Option<&AnyObject>) {
            retry_monitor();
        }

        #[unsafe(method(togglePause:))]
        fn toggle_pause(&self, _sender: Option<&AnyObject>) {
            update_settings(|s| s.paused = !s.paused);
            with_model(Model::clear);
            let paused = settings().paused;
            with_ui(|ui| {
                if paused {
                    ui.panel.orderOut(None);
                } else {
                    ui.panel.orderFrontRegardless();
                }
            });
        }

        #[unsafe(method(toggleShowFrame:))]
        fn toggle_show_frame(&self, _sender: Option<&AnyObject>) {
            update_settings(|s| s.show_frame = !s.show_frame);
        }

        #[unsafe(method(toggleLocked:))]
        fn toggle_locked(&self, _sender: Option<&AnyObject>) {
            update_settings(|s| s.locked = !s.locked);
            push(if settings().locked { "位置をロックしました" } else { "ドラッグで移動できます" }, true);
        }

        #[unsafe(method(resetPosition:))]
        fn reset_position(&self, sender: Option<&AnyObject>) {
            let mtm = MainThreadMarker::from(self);
            let position = OverlayPosition::ALL[sender_tag(sender).min(OverlayPosition::ALL.len() - 1)];
            let (w, h) = settings().window_size();
            let mut origin = None;
            with_ui(|ui| {
                ui.panel.place(mtm, position, NSSize::new(w, h));
                origin = Some(ui.panel.frame().origin);
            });
            if let Some(o) = origin {
                update_settings(|s| s.origin = Some((o.x, o.y)));
            }
            push(&format!("表示位置: {}", position.title()), true);
        }

        #[unsafe(method(setDisplayMode:))]
        fn set_display_mode(&self, sender: Option<&AnyObject>) {
            let mode = DisplayMode::ALL[sender_tag(sender).min(DisplayMode::ALL.len() - 1)];
            update_settings(|s| s.display_mode = mode);
        }

        #[unsafe(method(openSettings:))]
        fn open_settings(&self, _sender: Option<&AnyObject>) {
            open_settings(self);
        }

        #[unsafe(method(openPrivacySettings:))]
        fn open_privacy_settings(&self, _sender: Option<&AnyObject>) {
            monitor::request_permission();
            let url = NSString::from_str("x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent");
            if let Some(url) = NSURL::URLWithString(&url) {
                NSWorkspace::sharedWorkspace().openURL(&url);
            }
        }

        #[unsafe(method(quit:))]
        fn quit(&self, _sender: Option<&AnyObject>) {
            NSApplication::sharedApplication(MainThreadMarker::from(self)).terminate(None);
        }

        #[unsafe(method(settingChanged:))]
        fn setting_changed(&self, sender: &AnyObject) {
            let mut new = settings();
            with_ui(|ui| {
                if let Some(sui) = ui.settings_ui.borrow().as_ref() {
                    sui.apply(sender, &mut new);
                }
            });
            update_settings(|s| *s = new);
        }

        #[unsafe(method(testDisplay:))]
        fn test_display(&self, _sender: Option<&AnyObject>) {
            push("⌘⇧K", true);
            push("Hello, KeyC4ster ↩", false);
        }

        #[unsafe(method(resetAppearance:))]
        fn reset_appearance(&self, _sender: Option<&AnyObject>) {
            update_settings(Settings::reset_appearance);
        }
    }
);

impl Controller {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("must run on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--snapshot") {
        let dir = args.get(i + 1).map_or(".", String::as_str);
        crate::snapshot::run(mtm, dir);
        return;
    }
    // Dock に表示しないメニューバー常駐アプリ
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let controller = Controller::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*controller)));
    app.run();
}
