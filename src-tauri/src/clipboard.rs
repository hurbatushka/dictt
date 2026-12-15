//! History of what the user copies. A background thread notices clipboard changes (macOS change
//! count, Windows sequence number) and records new text. dictt's own writes (paste, restore, copy
//! from history) are marked first and skipped; password managers' concealed items are skipped too.
use crate::history::{self, Kind};
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// Text dictt itself put on the clipboard recently. Kept a few seconds: long enough for the
/// watcher to see the change, short enough not to hide the user copying the same text later.
static OWN: Mutex<VecDeque<(String, Instant)>> = Mutex::new(VecDeque::new());
const OWN_TTL: Duration = Duration::from_secs(4);
const POLL: Duration = Duration::from_millis(700);
/// A bigger copy (a whole file, a log) is not worth keeping in the list.
const MAX_CHARS: usize = 20_000;

pub fn mark_own(text: &str) {
    let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
    own.retain(|(_, at)| at.elapsed() < OWN_TTL);
    own.push_back((text.to_string(), Instant::now()));
}

fn take_own(text: &str) -> bool {
    let mut own = OWN.lock().unwrap_or_else(|e| e.into_inner());
    own.retain(|(_, at)| at.elapsed() < OWN_TTL);
    match own.iter().position(|(t, _)| t == text) {
        Some(i) => {
            own.remove(i);
            true
        }
        None => false,
    }
}

/// Whether a changed clipboard text belongs in the history.
fn worth_keeping(text: &str) -> bool {
    !text.trim().is_empty() && text.chars().count() <= MAX_CHARS
}

pub fn watch(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut seen = platform::change_count();
        loop {
            std::thread::sleep(POLL);
            let now = platform::change_count();
            if now == seen {
                continue;
            }
            seen = now;
            if !crate::settings::current(&app).clipboard_history || platform::concealed() {
                continue;
            }
            let Ok(text) = arboard::Clipboard::new().and_then(|mut c| c.get_text()) else {
                continue;
            };
            if take_own(&text) || !worth_keeping(&text) {
                continue;
            }
            let entry = history::add(&app, Kind::Copied, &text);
            let _ = app.emit("clipboard://added", entry);
        }
    });
}

#[cfg(target_os = "macos")]
mod platform {
    use objc2_app_kit::NSPasteboard;

    pub fn change_count() -> isize {
        NSPasteboard::generalPasteboard().changeCount()
    }

    /// Password managers mark secrets with these types (nspasteboard.org convention).
    pub fn concealed() -> bool {
        let pb = NSPasteboard::generalPasteboard();
        let Some(types) = pb.types() else {
            return false;
        };
        types.iter().any(|t| {
            let t = t.to_string();
            t == "org.nspasteboard.ConcealedType" || t == "org.nspasteboard.TransientType"
        })
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use windows::Win32::System::DataExchange::{
        GetClipboardSequenceNumber, IsClipboardFormatAvailable, RegisterClipboardFormatW,
    };
    use windows::core::w;

    pub fn change_count() -> u32 {
        unsafe { GetClipboardSequenceNumber() }
    }

    /// Password managers ask clipboard monitors to skip secrets with this format.
    pub fn concealed() -> bool {
        unsafe {
            let f = RegisterClipboardFormatW(w!("ExcludeClipboardContentFromMonitorProcessing"));
            f != 0 && IsClipboardFormatAvailable(f).is_ok()
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod platform {
    pub fn change_count() -> u32 {
        0
    }
    pub fn concealed() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_writes_are_skipped_once() {
        mark_own("пример текста dictt");
        assert!(take_own("пример текста dictt"));
        assert!(
            !take_own("пример текста dictt"),
            "the user copying it again is kept"
        );
        assert!(!take_own("что-то другое"));
    }

    #[test]
    fn keeps_only_real_text() {
        assert!(!worth_keeping("  \n"));
        assert!(worth_keeping("ссылка"));
        assert!(!worth_keeping(&"а".repeat(MAX_CHARS + 1)));
    }
}
