//! macOS helpers for full-screen apps:
//! - `active()` tells whether the frontmost app's window covers a whole display (native full screen);
//! - `make_panel()` turns the HUD window into a non-activating `NSPanel`: macOS only lets panels,
//!   not ordinary windows of other apps, appear on a full-screen Space.
#![cfg(target_os = "macos")]

use core_foundation::base::{CFType, TCFType};
use core_foundation::dictionary::CFDictionary;
use core_foundation::number::CFNumber;
use core_foundation::string::CFString;
use core_graphics::display::CGDisplay;
use core_graphics::window::{
    copy_window_info, kCGNullWindowID, kCGWindowListExcludeDesktopElements,
    kCGWindowListOptionOnScreenOnly,
};

fn num(d: &CFDictionary<CFString, CFType>, key: &'static str) -> Option<f64> {
    d.find(CFString::from_static_string(key))?
        .downcast::<CFNumber>()?
        .to_f64()
}

/// True when the topmost normal window of another app fills an entire display.
pub fn active() -> bool {
    let Some(list) = copy_window_info(
        kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
        kCGNullWindowID,
    ) else {
        return false;
    };
    let me = std::process::id() as f64;
    let displays: Vec<_> = CGDisplay::active_displays()
        .unwrap_or_default()
        .into_iter()
        .map(|id| CGDisplay::new(id).bounds())
        .collect();
    for ptr in list.get_all_values() {
        // SAFETY: every element of the window info array is a CFDictionary.
        let d: CFDictionary<CFString, CFType> =
            unsafe { CFDictionary::wrap_under_get_rule(ptr as _) };
        if num(&d, "kCGWindowLayer") != Some(0.0) || num(&d, "kCGWindowOwnerPID") == Some(me) {
            continue;
        }
        let Some(b) = d
            .find(CFString::from_static_string("kCGWindowBounds"))
            .and_then(|v| v.downcast::<CFDictionary>())
        else {
            return false;
        };
        // SAFETY: the bounds value is a CFDictionary of CFString -> CFNumber.
        let b: CFDictionary<CFString, CFType> =
            unsafe { CFDictionary::wrap_under_get_rule(b.as_concrete_TypeRef()) };
        let (Some(x), Some(y), Some(w), Some(h)) = (
            num(&b, "X"),
            num(&b, "Y"),
            num(&b, "Width"),
            num(&b, "Height"),
        ) else {
            return false;
        };
        let near = |a: f64, b: f64| (a - b).abs() < 2.0;
        return displays.iter().any(|r| {
            near(r.origin.x, x)
                && near(r.origin.y, y)
                && near(r.size.width, w)
                && near(r.size.height, h)
        });
    }
    false
}

unsafe extern "C" {
    fn object_setClass(
        obj: *mut std::ffi::c_void,
        cls: *const std::ffi::c_void,
    ) -> *const std::ffi::c_void;
}

/// Re-classes the window as a non-activating, floating `NSPanel`. Main thread only.
pub fn make_panel(w: &tauri::WebviewWindow) {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    let Some(panel) = AnyClass::get(c"NSPanel") else {
        return;
    };
    let Ok(ns) = w.ns_window() else { return };
    if ns.is_null() {
        return;
    }
    // SAFETY: main thread; `ns` is the live NSWindow; NSPanel is an NSWindow subclass
    // (the same approach as the tauri-nspanel crate).
    unsafe {
        object_setClass(ns, panel as *const AnyClass as *const _);
        let obj = ns as *mut AnyObject;
        let mask: usize = msg_send![obj, styleMask];
        // NSWindowStyleMaskNonactivatingPanel: never steals focus from the app being typed into
        let _: () = msg_send![obj, setStyleMask: mask | (1 << 7)];
        let _: () = msg_send![obj, setFloatingPanel: true];
        let _: () = msg_send![obj, setBecomesKeyOnlyIfNeeded: true];
        let _: () = msg_send![obj, setHidesOnDeactivate: false];
    }
}
