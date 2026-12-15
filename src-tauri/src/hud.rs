//! The `hud` indicator window: background, position, show / hide.
use crate::settings::{self, Background, Position, Settings};
use std::sync::atomic::{AtomicU32, Ordering};
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, WebviewWindow};

/// Corner radius (x10) of the vibrancy view currently applied; 0 = none.
static VIBRANCY: AtomicU32 = AtomicU32::new(0);

/// Window size in logical px. Floating capsules get a window exactly their size, so native
/// glass covers only the capsule (must match src/features/hud/indicator.css).
fn window_size(s: &Settings) -> (f64, f64) {
    if island(s) {
        return (320.0, 60.0);
    }
    match s.indicator.look.as_str() {
        "blob" => (44.0, 44.0),
        "wave" => (84.0, 26.0),
        "matrix" => ((22.0 * 2.5 + 21.0 * 1.5 + 20.0_f64).ceil(), 26.0),
        _ => ((7.0 * 2.5 + 6.0 * 2.0 + 20.0_f64).ceil(), 26.0),
    }
}

pub fn init(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("hud") {
        #[cfg(target_os = "macos")]
        crate::fullscreen::make_panel(&w);
        // Windows: never take focus from the app the text goes into
        #[cfg(target_os = "windows")]
        let _ = w.set_focusable(false);
        let _ = w.set_ignore_cursor_events(true);
        let _ = w.set_visible_on_all_workspaces(true);
        let _ = w.set_always_on_top(true);
    }
}

fn island(s: &Settings) -> bool {
    matches!(s.indicator.position, Position::Notch | Position::Island)
}

fn apply_background(w: &WebviewWindow, s: &Settings) {
    let (_, h) = window_size(s);
    let own_look = matches!(s.indicator.look.as_str(), "blob" | "edge");
    // Windows acrylic always fills the whole window rectangle, with square corners:
    // there the capsule draws a translucent background in CSS instead
    let native = cfg!(target_os = "macos");
    let want = if native && s.indicator.background == Background::Glass && !island(s) && !own_look {
        (h * 5.0) as u32
    } else {
        0
    };
    let have = VIBRANCY.load(Ordering::Relaxed);
    if want == have {
        return;
    }
    // macOS 26+: real Liquid Glass; older systems fall back to the HUD blur material
    #[cfg(target_os = "macos")]
    if glass::set(w, (want != 0).then_some(h / 2.0)) {
        VIBRANCY.store(want, Ordering::Relaxed);
        return;
    }
    if have != 0 {
        #[cfg(target_os = "macos")]
        let _ = window_vibrancy::clear_vibrancy(w);
        #[cfg(target_os = "windows")]
        let _ = window_vibrancy::clear_acrylic(w);
    }
    let mut applied = 0;
    if want != 0 {
        #[cfg(target_os = "macos")]
        let ok = window_vibrancy::apply_vibrancy(
            w,
            window_vibrancy::NSVisualEffectMaterial::HudWindow,
            None,
            Some(h / 2.0),
        )
        .is_ok();
        #[cfg(target_os = "windows")]
        let ok = window_vibrancy::apply_acrylic(w, Some((18, 18, 18, 125))).is_ok();
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let ok = false;
        if ok {
            applied = want;
        }
    }
    VIBRANCY.store(applied, Ordering::Relaxed);
}

/// Liquid Glass behind the webview via `NSGlassEffectView` (macOS 26+), looked up at runtime.
#[cfg(target_os = "macos")]
mod glass {
    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::NSRect;
    use std::sync::atomic::{AtomicPtr, Ordering};
    use tauri::WebviewWindow;

    static VIEW: AtomicPtr<AnyObject> = AtomicPtr::new(std::ptr::null_mut());

    /// Makes the glass exactly as big as the window content.
    pub fn fit(w: &WebviewWindow) {
        let view = VIEW.load(Ordering::Relaxed);
        let Ok(ns) = w.ns_window() else { return };
        if view.is_null() || ns.is_null() {
            return;
        }
        // SAFETY: main thread; both pointers are live AppKit objects.
        unsafe {
            let content: *mut AnyObject = msg_send![ns as *mut AnyObject, contentView];
            if content.is_null() {
                return;
            }
            let bounds: NSRect = msg_send![content, bounds];
            let _: () = msg_send![view, setFrame: bounds];
        }
    }

    /// `Some(radius)` shows the glass, `None` hides it. Returns false when unavailable.
    /// Main thread only.
    pub fn set(w: &WebviewWindow, radius: Option<f64>) -> bool {
        let Some(cls) = AnyClass::get(c"NSGlassEffectView") else {
            return false;
        };
        let Ok(ns) = w.ns_window() else { return false };
        if ns.is_null() {
            return false;
        }
        // SAFETY: main thread; `ns` is the live NSWindow; selectors exist on NSView / NSGlassEffectView.
        unsafe {
            let mut view = VIEW.load(Ordering::Relaxed);
            if view.is_null() {
                if radius.is_none() {
                    return true;
                }
                let content: *mut AnyObject = msg_send![ns as *mut AnyObject, contentView];
                if content.is_null() {
                    return false;
                }
                let bounds: NSRect = msg_send![content, bounds];
                let alloc: *mut AnyObject = msg_send![cls, alloc];
                view = msg_send![alloc, initWithFrame: bounds];
                if view.is_null() {
                    return false;
                }
                // NSViewWidthSizable | NSViewHeightSizable
                let _: () = msg_send![view, setAutoresizingMask: 18usize];
                // NSGlassEffectViewStyleClear = 1: the most transparent Liquid Glass
                let _: () = msg_send![view, setStyle: 1isize];
                // NSWindowBelow = -1: behind the webview
                let _: () = msg_send![content, addSubview: view, positioned: -1isize, relativeTo: std::ptr::null_mut::<AnyObject>()];
                VIEW.store(view, Ordering::Relaxed);
            }
            match radius {
                Some(r) => {
                    let _: () = msg_send![view, setCornerRadius: r];
                    let _: () = msg_send![view, setHidden: false];
                }
                None => {
                    let _: () = msg_send![view, setHidden: true];
                }
            }
        }
        true
    }
}

/// The monitor under the mouse pointer (the one the user works on), else the primary one.
fn current_monitor(app: &AppHandle) -> Option<tauri::Monitor> {
    let cursor = app
        .cursor_position()
        .unwrap_or(PhysicalPosition::new(0.0, 0.0));
    let monitors = app.available_monitors().unwrap_or_default();
    monitors
        .iter()
        .find(|m| {
            let (p, z) = (m.position(), m.size());
            cursor.x >= p.x as f64
                && cursor.x < (p.x + z.width as i32) as f64
                && cursor.y >= p.y as f64
                && cursor.y < (p.y + z.height as i32) as f64
        })
        .cloned()
        .or_else(|| app.primary_monitor().ok().flatten())
}

fn edge(s: &Settings) -> bool {
    s.indicator.look == "edge"
}

/// "Edge" look: the window covers the whole monitor (clicks pass through it).
fn cover_monitor(app: &AppHandle, w: &WebviewWindow) {
    let Some(m) = current_monitor(app) else {
        return;
    };
    let _ = w.set_size(tauri::PhysicalSize::new(m.size().width, m.size().height));
    let _ = w.set_position(*m.position());
}

fn position(app: &AppHandle, w: &WebviewWindow, s: &Settings) {
    let cursor = app
        .cursor_position()
        .unwrap_or(PhysicalPosition::new(0.0, 0.0));
    let mon = current_monitor(app);
    let Some(m) = mon else { return };
    let Ok(size) = w.outer_size() else { return };
    let k = m.scale_factor();
    let (mx, my, mw, mh) = (
        m.position().x,
        m.position().y,
        m.size().width as i32,
        m.size().height as i32,
    );
    let work = m.work_area();
    let (wx, wy, ww, wh) = (
        work.position.x,
        work.position.y,
        work.size.width as i32,
        work.size.height as i32,
    );
    let (w_, h_) = (size.width as i32, size.height as i32);
    let d = |v: f64| (v * k) as i32;
    let center = |x: i32, width: i32| x + (width - w_) / 2;
    let (x, y) = match s.indicator.position {
        Position::Bottom => (center(wx, ww), wy + wh - h_ - d(24.0)),
        Position::Top => (center(wx, ww), wy + d(12.0)),
        Position::Corner => (wx + ww - w_ - d(24.0), wy + wh - h_ - d(24.0)),
        Position::Notch | Position::Island => (center(mx, mw), my),
        Position::Cursor => (
            ((cursor.x as i32) + d(16.0)).clamp(mx, mx + mw - w_),
            ((cursor.y as i32) + d(20.0)).clamp(my, my + mh - h_),
        ),
    };
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

#[cfg(target_os = "macos")]
fn order_front(w: &WebviewWindow, high: bool) -> bool {
    use objc2_app_kit::NSWindow;
    let Ok(ptr) = w.ns_window() else { return false };
    if ptr.is_null() {
        return false;
    }
    // SAFETY: the pointer is the live NSWindow of this webview window.
    let win = unsafe { &*(ptr as *const NSWindow) };
    // 3 = floating, 26 = above the status window level (menu bar)
    win.setLevel(if high { 26 } else { 3 });
    // CanJoinAllSpaces | Stationary | IgnoresCycle | FullScreenAuxiliary:
    // show on every Space, including over full-screen apps (the island then sits in the notch band)
    let behavior: usize = (1 << 0) | (1 << 4) | (1 << 6) | (1 << 8);
    // SAFETY: main thread; NSWindowCollectionBehavior is an NSUInteger bit mask.
    unsafe {
        let _: () = objc2::msg_send![win, setCollectionBehavior: behavior];
    }
    win.orderFrontRegardless();
    true
}

#[cfg(not(target_os = "macos"))]
fn order_front(_w: &WebviewWindow, _high: bool) -> bool {
    false
}

/// Resizes the window right away. Tauri's `set_size` is queued to the event loop, so the
/// glass view and the position below would be computed for the old (240x60) window:
/// the capsule then sat in a big grey rectangle.
#[cfg(target_os = "macos")]
fn resize_now(w: &WebviewWindow, ww: f64, wh: f64) {
    use objc2_app_kit::NSWindow;
    use objc2_foundation::NSSize;
    if let Ok(ptr) = w.ns_window()
        && !ptr.is_null()
    {
        // SAFETY: main thread (show_now runs there); the pointer is the live NSWindow.
        let win = unsafe { &*(ptr as *const NSWindow) };
        win.setContentSize(NSSize::new(ww, wh));
        glass::fit(w);
        return;
    }
    let _ = w.set_size(LogicalSize::new(ww, wh));
}

#[cfg(not(target_os = "macos"))]
fn resize_now(w: &WebviewWindow, ww: f64, wh: f64) {
    let _ = w.set_size(LogicalSize::new(ww, wh));
}

/// AppKit (window level, vibrancy, ordering) must only be touched on the main thread,
/// otherwise macOS kills the app. `show`/`hide` are called from worker threads.
pub fn show(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || show_now(&a));
}

/// Settings with the full-screen override applied; None = do not show the indicator.
fn effective(s: Settings) -> Option<Settings> {
    #[cfg(target_os = "macos")]
    {
        let pos = match s.indicator.fullscreen.as_str() {
            "notch" => Some(Position::Notch),
            "island" => Some(Position::Island),
            "top" => Some(Position::Top),
            "cursor" => Some(Position::Cursor),
            "hidden" => None,
            _ => return Some(s),
        };
        if !crate::fullscreen::active() {
            return Some(s);
        }
        let mut s = s;
        s.indicator.position = pos?;
        Some(s)
    }
    #[cfg(not(target_os = "macos"))]
    Some(s)
}

fn show_now(app: &AppHandle) {
    let Some(w) = app.get_webview_window("hud") else {
        return;
    };
    // a suggestion card may have made the window clickable
    let _ = w.set_ignore_cursor_events(true);
    let Some(s) = effective(settings::current(app)) else {
        return;
    };
    let _ = app.emit_to(
        "hud",
        "hud://position",
        serde_json::json!({ "position": s.indicator.position }),
    );
    if edge(&s) {
        apply_background(&w, &s);
        cover_monitor(app, &w);
    } else {
        let (ww, wh) = window_size(&s);
        resize_now(&w, ww, wh);
        apply_background(&w, &s);
        position(app, &w, &s);
    }
    // the edge glow goes over the menu bar, like Siri
    if !order_front(&w, island(&s) || edge(&s)) {
        let _ = w.show();
    }
}

pub fn hide(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = a.get_webview_window("hud") {
            let _ = w.hide();
        }
    });
}

/// Size of the «Добавить в словарь?» card (src/features/hud/suggest.css).
const SUGGEST: (f64, f64) = (360.0, 64.0);

/// Shows the dictionary suggestion card; it takes clicks until it is answered.
pub fn show_suggestion(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Some(w) = a.get_webview_window("hud") else {
            return;
        };
        let mut s = settings::current(&a);
        s.indicator.look = "bars".into();
        s.indicator.background = Background::None;
        if island(&s) || s.indicator.position == Position::Cursor {
            s.indicator.position = Position::Top;
        }
        resize_now(&w, SUGGEST.0, SUGGEST.1);
        apply_background(&w, &s);
        position(&a, &w, &s);
        let _ = w.set_ignore_cursor_events(false);
        if !order_front(&w, false) {
            let _ = w.show();
        }
    });
}

pub fn end_suggestion(app: &AppHandle) {
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = a.get_webview_window("hud") {
            let _ = w.set_ignore_cursor_events(true);
            let _ = w.hide();
        }
    });
}
