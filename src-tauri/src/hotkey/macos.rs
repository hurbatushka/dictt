//! Listen-only CGEventTap on its own thread with a CFRunLoop.
use core_foundation::base::TCFType;
use core_foundation::runloop::{CFRunLoop, kCFRunLoopCommonModes};
use core_graphics::event::{
    CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement,
    CGEventType, EventField,
};
use std::collections::HashSet;
use std::sync::Mutex;
use std::time::Duration;

fn modifier_flag(code: u32) -> Option<CGEventFlags> {
    Some(match code {
        54 | 55 => CGEventFlags::CGEventFlagCommand,
        58 | 61 => CGEventFlags::CGEventFlagAlternate,
        56 | 60 => CGEventFlags::CGEventFlagShift,
        59 | 62 => CGEventFlags::CGEventFlagControl,
        63 => CGEventFlags::CGEventFlagSecondaryFn,
        57 => CGEventFlags::CGEventFlagAlphaShift,
        _ => return None,
    })
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGPreflightListenEventAccess() -> bool;
    fn CGRequestListenEventAccess() -> bool;
    fn CGEventTapEnable(tap: *const std::ffi::c_void, enable: bool);
    fn CFRunLoopStop(rl: *const std::ffi::c_void);
}

/// "Input Monitoring" permission: without it macOS silently drops keyboard events from the tap.
pub fn input_monitoring() -> bool {
    unsafe { CGPreflightListenEventAccess() }
}

/// Mach port of the live tap, to re-enable it when the system switches it off.
static TAP_PORT: std::sync::atomic::AtomicPtr<std::ffi::c_void> =
    std::sync::atomic::AtomicPtr::new(std::ptr::null_mut());

pub fn spawn(on_key: impl Fn(u32, bool) + Send + Sync + 'static) {
    let _ = std::thread::Builder::new()
        .name("dictt-hotkey".into())
        .spawn(move || {
            // ask once: adds dictt to Privacy > Input Monitoring and shows the system prompt
            if !input_monitoring() {
                unsafe { CGRequestListenEventAccess() };
            }
            let on_key = std::sync::Arc::new(on_key);
            loop {
                // a tap created without permission stays deaf forever, so wait for it first
                if !input_monitoring() && !crate::permissions::accessibility(false) {
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
                let pressed: std::sync::Arc<Mutex<HashSet<u32>>> = Default::default();
                let cb = on_key.clone();
                let tap = CGEventTap::new(
                    CGEventTapLocation::Session,
                    CGEventTapPlacement::HeadInsertEventTap,
                    CGEventTapOptions::ListenOnly,
                    vec![
                        CGEventType::FlagsChanged,
                        CGEventType::KeyDown,
                        CGEventType::KeyUp,
                    ],
                    move |_proxy, etype, event| {
                        let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE)
                            as u32;
                        match etype {
                            CGEventType::TapDisabledByTimeout
                            | CGEventType::TapDisabledByUserInput => {
                                let port = TAP_PORT.load(std::sync::atomic::Ordering::Relaxed);
                                if !port.is_null() {
                                    log::warn!("event tap was disabled by the system, re-enabling");
                                    unsafe { CGEventTapEnable(port, true) };
                                }
                            }
                            CGEventType::KeyDown => {
                                if event
                                    .get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT)
                                    == 0
                                {
                                    cb(code, true)
                                }
                            }
                            CGEventType::KeyUp => cb(code, false),
                            CGEventType::FlagsChanged => {
                                if let Some(flag) = modifier_flag(code) {
                                    let set = event.get_flags().contains(flag);
                                    let Ok(mut p) = pressed.lock() else {
                                        return None;
                                    };
                                    let was = p.contains(&code);
                                    if set && !was {
                                        p.insert(code);
                                        cb(code, true);
                                    } else if was || !set {
                                        p.remove(&code);
                                        if was {
                                            cb(code, false);
                                        }
                                    }
                                }
                            }
                            _ => {}
                        }
                        None
                    },
                );
                match tap {
                    Ok(tap) => {
                        let Ok(source) = tap.mach_port.create_runloop_source(0) else {
                            continue;
                        };
                        TAP_PORT.store(
                            tap.mach_port.as_concrete_TypeRef() as *mut _,
                            std::sync::atomic::Ordering::Relaxed,
                        );
                        let rl = CFRunLoop::get_current();
                        rl.add_source(&source, unsafe { kCFRunLoopCommonModes });
                        tap.enable();
                        log::info!(
                            "hotkey event tap started (input monitoring: {})",
                            input_monitoring()
                        );
                        if !input_monitoring() {
                            // created without Input Monitoring: rebuild the tap as soon as it is granted
                            let rl_ptr = rl.as_concrete_TypeRef() as usize;
                            std::thread::spawn(move || {
                                while !input_monitoring() {
                                    std::thread::sleep(Duration::from_secs(2));
                                }
                                log::info!("input monitoring granted, restarting the event tap");
                                unsafe { CFRunLoopStop(rl_ptr as *const std::ffi::c_void) };
                            });
                        }
                        CFRunLoop::run_current();
                        TAP_PORT.store(std::ptr::null_mut(), std::sync::atomic::Ordering::Relaxed);
                    }
                    Err(_) => std::thread::sleep(Duration::from_secs(3)),
                }
            }
        });
}

pub fn is_modifier(code: u32) -> bool {
    modifier_flag(code).is_some()
}

pub fn family(code: u32) -> u32 {
    match code {
        54 => 55,
        61 => 58,
        60 => 56,
        62 => 59,
        c => c,
    }
}

/// Short name for a key inside a combination: "⌘", "⌥", "D".
pub fn short_label(code: u32) -> String {
    match family(code) {
        55 => "⌘".into(),
        58 => "⌥".into(),
        56 => "⇧".into(),
        59 => "⌃".into(),
        63 => "fn".into(),
        _ => {
            let l = label(code);
            l.strip_prefix("Клавиша ").map(str::to_string).unwrap_or(l)
        }
    }
}

pub fn label(code: u32) -> String {
    let s = match code {
        61 => "Правый ⌥ Option",
        58 => "Левый ⌥ Option",
        54 => "Правый ⌘ Cmd",
        55 => "Левый ⌘ Cmd",
        60 => "Правый ⇧ Shift",
        56 => "Левый ⇧ Shift",
        62 => "Правый ⌃ Ctrl",
        59 => "Левый ⌃ Ctrl",
        63 => "Fn",
        57 => "Caps Lock",
        53 => "Esc",
        49 => "Пробел",
        36 => "Return",
        48 => "Tab",
        51 => "Delete",
        122 => "F1",
        120 => "F2",
        99 => "F3",
        118 => "F4",
        96 => "F5",
        97 => "F6",
        98 => "F7",
        100 => "F8",
        101 => "F9",
        109 => "F10",
        103 => "F11",
        111 => "F12",
        105 => "F13",
        107 => "F14",
        113 => "F15",
        106 => "F16",
        64 => "F17",
        79 => "F18",
        80 => "F19",
        90 => "F20",
        _ => {
            const LETTERS: &[(u32, &str)] = &[
                (0, "A"),
                (11, "B"),
                (8, "C"),
                (2, "D"),
                (14, "E"),
                (3, "F"),
                (5, "G"),
                (4, "H"),
                (34, "I"),
                (38, "J"),
                (40, "K"),
                (37, "L"),
                (46, "M"),
                (45, "N"),
                (31, "O"),
                (35, "P"),
                (12, "Q"),
                (15, "R"),
                (1, "S"),
                (17, "T"),
                (32, "U"),
                (9, "V"),
                (13, "W"),
                (7, "X"),
                (16, "Y"),
                (6, "Z"),
                (18, "1"),
                (19, "2"),
                (20, "3"),
                (21, "4"),
                (23, "5"),
                (22, "6"),
                (26, "7"),
                (28, "8"),
                (25, "9"),
                (29, "0"),
                (50, "`"),
            ];
            return LETTERS
                .iter()
                .find(|(c, _)| *c == code)
                .map(|(_, n)| n.to_string())
                .unwrap_or_else(|| format!("Клавиша {code}"));
        }
    };
    s.to_string()
}
