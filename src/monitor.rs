//! CGEventTap でシステム全体のキー入力を監視する（listenOnly なので入力には干渉しない）

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::ptr::NonNull;

use objc2_app_kit::NSEvent;
use objc2_core_foundation::{CFMachPort, CFRetained, CFRunLoop, kCFRunLoopCommonModes};
use objc2_core_graphics::{
    CGEvent, CGEventField, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventTapProxy, CGEventType, CGPreflightListenEventAccess, CGRequestListenEventAccess,
};

pub enum KeyEvent {
    KeyDown {
        key_code: i64,
        flags: u64,
        chars: Option<String>,
        is_repeat: bool,
    },
    FlagsChanged {
        flags: u64,
    },
}

thread_local! {
    static TAP: RefCell<Option<CFRetained<CFMachPort>>> = const { RefCell::new(None) };
    static HANDLER: Cell<Option<fn(KeyEvent)>> = const { Cell::new(None) };
}

pub fn has_permission() -> bool {
    CGPreflightListenEventAccess()
}

pub fn request_permission() -> bool {
    CGRequestListenEventAccess()
}

pub fn is_running() -> bool {
    TAP.with_borrow(|t| t.is_some())
}

/// 監視を始める。許可がないなどで作れなければ false
pub fn start(handler: fn(KeyEvent)) -> bool {
    if is_running() {
        return true;
    }
    HANDLER.set(Some(handler));
    let mask = (1u64 << CGEventType::KeyDown.0) | (1u64 << CGEventType::FlagsChanged.0);
    let Some(tap) = (unsafe {
        CGEvent::tap_create(
            CGEventTapLocation::SessionEventTap,
            CGEventTapPlacement::HeadInsertEventTap,
            CGEventTapOptions::ListenOnly,
            mask,
            Some(callback),
            std::ptr::null_mut(),
        )
    }) else {
        return false;
    };
    let Some(source) = CFMachPort::new_run_loop_source(None, Some(&tap), 0) else {
        return false;
    };
    if let Some(run_loop) = CFRunLoop::main() {
        run_loop.add_source(Some(&source), unsafe { kCFRunLoopCommonModes });
    }
    CGEvent::tap_enable(&tap, true);
    TAP.set(Some(tap));
    true
}

unsafe extern "C-unwind" fn callback(
    _proxy: CGEventTapProxy,
    event_type: CGEventType,
    event: NonNull<CGEvent>,
    _user_info: *mut c_void,
) -> *mut CGEvent {
    let cg = unsafe { event.as_ref() };
    let key_event = match event_type {
        CGEventType::TapDisabledByTimeout | CGEventType::TapDisabledByUserInput => {
            TAP.with_borrow(|t| {
                if let Some(tap) = t {
                    CGEvent::tap_enable(tap, true);
                }
            });
            None
        }
        CGEventType::KeyDown => {
            let key_code =
                CGEvent::integer_value_field(Some(cg), CGEventField::KeyboardEventKeycode);
            let is_repeat =
                CGEvent::integer_value_field(Some(cg), CGEventField::KeyboardEventAutorepeat) != 0;
            // charactersIgnoringModifiers は Shift のみ反映される（a → A, 1 → !）
            let chars = NSEvent::eventWithCGEvent(cg)
                .and_then(|e| e.charactersIgnoringModifiers())
                .map(|s| s.to_string());
            Some(KeyEvent::KeyDown {
                key_code,
                flags: CGEvent::flags(Some(cg)).0,
                chars,
                is_repeat,
            })
        }
        CGEventType::FlagsChanged => Some(KeyEvent::FlagsChanged {
            flags: CGEvent::flags(Some(cg)).0,
        }),
        _ => None,
    };
    if let Some(e) = key_event
        && let Some(handler) = HANDLER.get()
    {
        handler(e);
    }
    event.as_ptr()
}
