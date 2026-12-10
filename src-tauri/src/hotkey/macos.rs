//! Listen-only CGEventTap on its own thread with a CFRunLoop.
use core_foundation::runloop::{kCFRunLoopCommonModes, CFRunLoop};
use core_graphics::event::{
    CGEventFlags, CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, EventField,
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

pub fn spawn(on_key: impl Fn(u32, bool) + Send + Sync + 'static) {
    let _ = std::thread::Builder::new().name("dictt-hotkey".into()).spawn(move || {
        let on_key = std::sync::Arc::new(on_key);
        loop {
            let pressed: std::sync::Arc<Mutex<HashSet<u32>>> = Default::default();
            let cb = on_key.clone();
            let tap = CGEventTap::new(
                CGEventTapLocation::Session,
                CGEventTapPlacement::HeadInsertEventTap,
                CGEventTapOptions::ListenOnly,
                vec![CGEventType::FlagsChanged, CGEventType::KeyDown, CGEventType::KeyUp],
                move |_proxy, etype, event| {
                    let code = event.get_integer_value_field(EventField::KEYBOARD_EVENT_KEYCODE) as u32;
                    match etype {
                        CGEventType::KeyDown => {
                            if event.get_integer_value_field(EventField::KEYBOARD_EVENT_AUTOREPEAT) == 0 {
                                cb(code, true)
                            }
                        }
                        CGEventType::KeyUp => cb(code, false),
                        CGEventType::FlagsChanged => {
                            if let Some(flag) = modifier_flag(code) {
                                let set = event.get_flags().contains(flag);
                                let Ok(mut p) = pressed.lock() else { return None };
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
                    let Ok(source) = tap.mach_port.create_runloop_source(0) else { continue };
                    let rl = CFRunLoop::get_current();
                    rl.add_source(&source, unsafe { kCFRunLoopCommonModes });
                    tap.enable();
                    log::info!("hotkey event tap started");
                    CFRunLoop::run_current();
                }
                Err(_) => {
                    // no permission yet: retry until the user grants it
                    std::thread::sleep(Duration::from_secs(3));
                }
            }
        }
    });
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
        122 => "F1", 120 => "F2", 99 => "F3", 118 => "F4", 96 => "F5", 97 => "F6", 98 => "F7",
        100 => "F8", 101 => "F9", 109 => "F10", 103 => "F11", 111 => "F12",
        105 => "F13", 107 => "F14", 113 => "F15", 106 => "F16", 64 => "F17", 79 => "F18", 80 => "F19", 90 => "F20",
        _ => {
            const LETTERS: &[(u32, &str)] = &[
                (0, "A"), (11, "B"), (8, "C"), (2, "D"), (14, "E"), (3, "F"), (5, "G"), (4, "H"), (34, "I"),
                (38, "J"), (40, "K"), (37, "L"), (46, "M"), (45, "N"), (31, "O"), (35, "P"), (12, "Q"),
                (15, "R"), (1, "S"), (17, "T"), (32, "U"), (9, "V"), (13, "W"), (7, "X"), (16, "Y"), (6, "Z"),
                (18, "1"), (19, "2"), (20, "3"), (21, "4"), (23, "5"), (22, "6"), (26, "7"), (28, "8"),
                (25, "9"), (29, "0"), (50, "`"),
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
