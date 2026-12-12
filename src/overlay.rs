//! 常に最前面の透明ウインドウ（＝ボックス）。
//! マウスを乗せると枠が表示され、内側のドラッグで移動、端や角のドラッグでサイズ変更できる。
//! ロック中や、ボックスの外ではクリックが下のウインドウへ通る。

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSBackingStoreType, NSColor, NSCursor, NSEvent, NSEventType, NSPanel, NSResponder, NSScreen,
    NSView, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
};
use objc2_foundation::{NSObject, NSPoint, NSRect, NSSize};

use crate::app;
use crate::settings::OverlayPosition;

const EDGE_ZONE: f64 = 12.0;
const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const BOTTOM: u8 = 4;
const TOP: u8 = 8;
/// NSScreenSaverWindowLevel
const SCREEN_SAVER_LEVEL: isize = 1000;

#[derive(Default)]
pub struct PanelIvars {
    drag_start: Cell<Option<NSPoint>>,
    drag_frame: Cell<NSRect>,
    drag_edges: Cell<u8>,
    hovering: Cell<bool>,
    locked: Cell<bool>,
    min_size: Cell<NSSize>,
}

define_class!(
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KCOverlayPanel"]
    #[ivars = PanelIvars]
    pub struct OverlayPanel;

    impl OverlayPanel {
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            false
        }

        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            false
        }

        // ドラッグで移動・サイズ変更
        #[unsafe(method(sendEvent:))]
        fn send_event(&self, event: &NSEvent) {
            let ivars = self.ivars();
            match event.r#type() {
                NSEventType::LeftMouseDown => {
                    let mouse = NSEvent::mouseLocation();
                    ivars.drag_start.set(Some(mouse));
                    ivars.drag_frame.set(self.frame());
                    let edges = self.edges_at(mouse);
                    ivars.drag_edges.set(edges);
                    if edges == 0 {
                        NSCursor::closedHandCursor().set();
                    }
                }
                NSEventType::LeftMouseDragged => self.drag(),
                NSEventType::LeftMouseUp => {
                    if ivars.drag_start.take().is_some() {
                        app::overlay_drag_ended(self.frame());
                        self.update_mouse_handling();
                    }
                }
                _ => unsafe {
                    let _: () = msg_send![super(self), sendEvent: event];
                },
            }
        }
    }
);

define_class!(
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KCOverlayView"]
    pub struct OverlayView;

    impl OverlayView {
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            app::draw_overlay(self.bounds());
        }

        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }
    }
);

impl OverlayView {
    fn new(mtm: MainThreadMarker, frame: NSRect) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), initWithFrame: frame] }
    }
}

impl OverlayPanel {
    pub fn new(mtm: MainThreadMarker, size: NSSize) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(PanelIvars::default());
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), size);
        let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
        let panel: Retained<Self> = unsafe {
            msg_send![super(this), initWithContentRect: rect, styleMask: style, backing: NSBackingStoreType::Buffered, defer: false]
        };
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        panel.setIgnoresMouseEvents(true);
        panel.setAcceptsMouseMovedEvents(true);
        panel.setLevel(SCREEN_SAVER_LEVEL);
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setHidesOnDeactivate(false);
        panel.ivars().min_size.set(NSSize::new(200.0, 60.0));

        let view = OverlayView::new(mtm, rect);
        panel.setContentView(Some(&view));
        panel
    }

    pub fn redraw(&self) {
        if let Some(view) = self.contentView() {
            view.setNeedsDisplay(true);
        }
    }

    pub fn set_locked(&self, locked: bool) {
        self.ivars().locked.set(locked);
        self.update_mouse_handling();
    }

    pub fn set_min_size(&self, size: NSSize) {
        self.ivars().min_size.set(size);
    }

    pub fn is_dragging(&self) -> bool {
        self.ivars().drag_start.get().is_some()
    }

    /// カーソルがボックス上にあるときだけマウスを受け付ける
    pub fn update_mouse_handling(&self) {
        let ivars = self.ivars();
        if ivars.drag_start.get().is_some() {
            return;
        }
        let mouse = NSEvent::mouseLocation();
        let over = !ivars.locked.get() && self.isVisible() && contains(self.frame(), mouse);
        if self.ignoresMouseEvents() == over {
            self.setIgnoresMouseEvents(!over);
        }
        if over {
            cursor_for(self.edges_at(mouse)).set();
        }
        if over != ivars.hovering.get() {
            ivars.hovering.set(over);
            if !over {
                NSCursor::arrowCursor().set();
            }
            app::overlay_hover_changed(over);
        }
    }

    fn edges_at(&self, mouse: NSPoint) -> u8 {
        let f = self.frame();
        let mut e = 0;
        if mouse.x - f.origin.x < EDGE_ZONE {
            e |= LEFT;
        }
        if f.origin.x + f.size.width - mouse.x < EDGE_ZONE {
            e |= RIGHT;
        }
        if mouse.y - f.origin.y < EDGE_ZONE {
            e |= BOTTOM;
        }
        if f.origin.y + f.size.height - mouse.y < EDGE_ZONE {
            e |= TOP;
        }
        e
    }

    fn drag(&self) {
        let ivars = self.ivars();
        let Some(start) = ivars.drag_start.get() else {
            return;
        };
        let now = NSEvent::mouseLocation();
        let (dx, dy) = (now.x - start.x, now.y - start.y);
        let s = ivars.drag_frame.get();
        let edges = ivars.drag_edges.get();
        if edges == 0 {
            self.setFrameOrigin(NSPoint::new(s.origin.x + dx, s.origin.y + dy));
            return;
        }
        let min = ivars.min_size.get();
        let mut f = s;
        if edges & RIGHT != 0 {
            f.size.width = (s.size.width + dx).max(min.width);
        }
        if edges & LEFT != 0 {
            f.size.width = (s.size.width - dx).max(min.width);
            f.origin.x = s.origin.x + s.size.width - f.size.width;
        }
        if edges & TOP != 0 {
            f.size.height = (s.size.height + dy).max(min.height);
        }
        if edges & BOTTOM != 0 {
            f.size.height = (s.size.height - dy).max(min.height);
            f.origin.y = s.origin.y + s.size.height - f.size.height;
        }
        let f = integral(f);
        self.setFrame_display(f, true);
        app::overlay_resized(f.size);
    }

    /// 設定からサイズを変えるときは「下端・横方向の中心」を保つ
    pub fn resize_to(&self, size: NSSize) {
        let f = self.frame();
        if self.is_dragging() || (f.size.width == size.width && f.size.height == size.height) {
            return;
        }
        let origin = NSPoint::new(
            f.origin.x + f.size.width / 2.0 - size.width / 2.0,
            f.origin.y,
        );
        self.setFrame_display(NSRect::new(origin, size), true);
    }

    /// マウスがある画面のプリセット位置に配置する
    pub fn place(&self, mtm: MainThreadMarker, position: OverlayPosition, size: NSSize) {
        let mouse = NSEvent::mouseLocation();
        let screens = NSScreen::screens(mtm);
        let screen = screens
            .iter()
            .find(|s| contains(s.frame(), mouse))
            .or_else(|| NSScreen::mainScreen(mtm));
        let Some(screen) = screen else { return };
        let v = screen.visibleFrame();
        let (ax, ay, aw, ah) = (
            v.origin.x + 8.0,
            v.origin.y + 8.0,
            v.size.width - 16.0,
            v.size.height - 16.0,
        );
        let x = match position {
            OverlayPosition::BottomLeft | OverlayPosition::TopLeft => ax,
            OverlayPosition::BottomRight | OverlayPosition::TopRight => ax + aw - size.width,
            _ => ax + aw / 2.0 - size.width / 2.0,
        };
        let y = if position.is_top() {
            ay + ah - size.height
        } else {
            ay
        };
        self.setFrame_display(NSRect::new(NSPoint::new(x, y), size), true);
    }

    /// 保存した位置が今の画面のどれかに重なるか
    pub fn is_on_screen(mtm: MainThreadMarker, rect: NSRect) -> bool {
        NSScreen::screens(mtm)
            .iter()
            .any(|s| intersects(s.visibleFrame(), rect))
    }
}

fn cursor_for(edges: u8) -> Retained<NSCursor> {
    #[allow(deprecated)]
    match edges {
        0 => NSCursor::openHandCursor(),
        LEFT | RIGHT => NSCursor::resizeLeftRightCursor(),
        TOP | BOTTOM => NSCursor::resizeUpDownCursor(),
        _ => NSCursor::crosshairCursor(), // 角
    }
}

fn contains(r: NSRect, p: NSPoint) -> bool {
    p.x >= r.origin.x
        && p.x < r.origin.x + r.size.width
        && p.y >= r.origin.y
        && p.y < r.origin.y + r.size.height
}

fn intersects(a: NSRect, b: NSRect) -> bool {
    a.origin.x < b.origin.x + b.size.width
        && b.origin.x < a.origin.x + a.size.width
        && a.origin.y < b.origin.y + b.size.height
        && b.origin.y < a.origin.y + a.size.height
}

fn integral(r: NSRect) -> NSRect {
    let x0 = r.origin.x.floor();
    let y0 = r.origin.y.floor();
    let x1 = (r.origin.x + r.size.width).ceil();
    let y1 = (r.origin.y + r.size.height).ceil();
    NSRect::new(NSPoint::new(x0, y0), NSSize::new(x1 - x0, y1 - y0))
}
