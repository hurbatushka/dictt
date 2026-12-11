//! Dictionary replacement and clipboard paste with clipboard restore.
use crate::settings::DictEntry;
use std::time::Duration;

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn replace_one(text: &str, from: &str, to: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let low: Vec<char> = chars.iter().map(|c| lower(*c)).collect();
    let pat: Vec<char> = from.chars().map(lower).collect();
    if pat.is_empty() {
        return text.to_string();
    }
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        let end = i + pat.len();
        let hit = end <= chars.len()
            && low[i..end] == pat[..]
            && (i == 0 || !is_word(chars[i - 1]) || !is_word(pat[0]))
            && (end == chars.len() || !is_word(chars[end]) || !is_word(pat[pat.len() - 1]));
        if hit {
            out.push_str(to);
            i = end;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

pub fn apply_dictionary(text: &str, dict: &[DictEntry]) -> String {
    let mut entries: Vec<&DictEntry> = dict.iter().filter(|e| !e.from.trim().is_empty()).collect();
    entries.sort_by_key(|e| std::cmp::Reverse(e.from.chars().count()));
    let mut out = text.to_string();
    for e in entries {
        out = replace_one(&out, e.from.trim(), &e.to);
    }
    out
}

pub fn copy_to_clipboard(text: &str) -> Result<(), String> {
    crate::clipboard::mark_own(text);
    arboard::Clipboard::new()
        .and_then(|mut c| c.set_text(text.to_string()))
        .map_err(|e| e.to_string())
}

/// Puts `text` on the clipboard, presses the paste shortcut, then after 400 ms puts back
/// everything the clipboard held before: text, but also a picture or copied files.
pub fn paste(text: &str, restore: bool) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    let saved = if restore { snapshot::take() } else { None };
    // dictt's own writes must not show up in the history of what the user copied
    crate::clipboard::mark_own(text);
    if restore && let Ok(old) = cb.get_text() {
        crate::clipboard::mark_own(&old);
    }
    cb.set_text(text.to_string()).map_err(|e| e.to_string())?;
    std::thread::sleep(Duration::from_millis(60));
    let result = press_paste();
    if let Some(saved) = saved {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            snapshot::put(saved);
        });
    }
    result
}

/// The whole clipboard, every item in every format, so a paste does not destroy a copied image.
mod snapshot {
    /// Bigger content (a long video copied in Finder) is left alone: dictt then only puts text.
    const MAX_BYTES: usize = 64 * 1024 * 1024;

    #[cfg(target_os = "macos")]
    pub struct Saved(Vec<Vec<(String, Vec<u8>)>>);

    #[cfg(target_os = "macos")]
    pub fn take() -> Option<Saved> {
        use objc2_app_kit::NSPasteboard;
        let pb = NSPasteboard::generalPasteboard();
        let items = pb.pasteboardItems()?;
        let mut out = Vec::new();
        let mut total = 0usize;
        for item in items.iter() {
            let mut formats = Vec::new();
            for t in item.types().iter() {
                if let Some(data) = item.dataForType(&t) {
                    let bytes = data.to_vec();
                    total += bytes.len();
                    if total > MAX_BYTES {
                        log::info!("clipboard too big to keep during paste");
                        return None;
                    }
                    formats.push((t.to_string(), bytes));
                }
            }
            out.push(formats);
        }
        (!out.is_empty()).then_some(Saved(out))
    }

    #[cfg(target_os = "macos")]
    pub fn put(saved: Saved) {
        use objc2::runtime::ProtocolObject;
        use objc2_app_kit::{NSPasteboard, NSPasteboardItem, NSPasteboardWriting};
        use objc2_foundation::{NSArray, NSData, NSString};
        let items: Vec<_> = saved
            .0
            .iter()
            .map(|formats| {
                let item = NSPasteboardItem::new();
                for (t, bytes) in formats {
                    let data = NSData::with_bytes(bytes);
                    item.setData_forType(&data, &NSString::from_str(t));
                }
                ProtocolObject::<dyn NSPasteboardWriting>::from_retained(item)
            })
            .collect();
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        if !pb.writeObjects(&NSArray::from_retained_slice(&items)) {
            log::warn!("clipboard restore failed");
        }
    }

    #[cfg(target_os = "windows")]
    pub struct Saved(Vec<(u32, Vec<u8>)>);

    #[cfg(target_os = "windows")]
    fn open() -> bool {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::System::DataExchange::OpenClipboard;
        // another program may hold the clipboard for a moment
        for _ in 0..10 {
            if unsafe { OpenClipboard(HWND::default()) }.is_ok() {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        false
    }

    /// Formats whose handle is a GDI object or owner-drawn, not memory that can be copied.
    #[cfg(target_os = "windows")]
    fn copyable(f: u32) -> bool {
        !matches!(f, 2 | 3 | 9 | 14 | 0x80 | 0x82 | 0x83 | 0x8E | 0x300..=0x3FF)
    }

    #[cfg(target_os = "windows")]
    pub fn take() -> Option<Saved> {
        use windows::Win32::Foundation::{HANDLE, HGLOBAL};
        use windows::Win32::System::DataExchange::{CloseClipboard, EnumClipboardFormats, GetClipboardData};
        use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
        if !open() {
            return None;
        }
        let mut out = Vec::new();
        let mut total = 0usize;
        let mut f = 0u32;
        let mut too_big = false;
        loop {
            f = unsafe { EnumClipboardFormats(f) };
            if f == 0 {
                break;
            }
            if !copyable(f) {
                continue;
            }
            let Ok(h): Result<HANDLE, _> = (unsafe { GetClipboardData(f) }) else { continue };
            let g = HGLOBAL(h.0);
            let size = unsafe { GlobalSize(g) };
            total += size;
            if total > MAX_BYTES {
                too_big = true;
                break;
            }
            let ptr = unsafe { GlobalLock(g) };
            if ptr.is_null() {
                continue;
            }
            let bytes = unsafe { std::slice::from_raw_parts(ptr as *const u8, size) }.to_vec();
            let _ = unsafe { GlobalUnlock(g) };
            out.push((f, bytes));
        }
        let _ = unsafe { CloseClipboard() };
        if too_big {
            log::info!("clipboard too big to keep during paste");
            return None;
        }
        (!out.is_empty()).then_some(Saved(out))
    }

    #[cfg(target_os = "windows")]
    pub fn put(saved: Saved) {
        use windows::Win32::Foundation::{GlobalFree, HANDLE};
        use windows::Win32::System::DataExchange::{CloseClipboard, EmptyClipboard, SetClipboardData};
        use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock};
        if !open() {
            log::warn!("clipboard restore failed: busy");
            return;
        }
        let _ = unsafe { EmptyClipboard() };
        for (f, bytes) in saved.0 {
            let Ok(g) = (unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes.len().max(1)) }) else { continue };
            let ptr = unsafe { GlobalLock(g) };
            if ptr.is_null() {
                let _ = unsafe { GlobalFree(g) };
                continue;
            }
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr as *mut u8, bytes.len()) };
            let _ = unsafe { GlobalUnlock(g) };
            // on success the clipboard owns the memory; on failure it is ours to free
            if unsafe { SetClipboardData(f, HANDLE(g.0)) }.is_err() {
                let _ = unsafe { GlobalFree(g) };
            }
        }
        let _ = unsafe { CloseClipboard() };
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub struct Saved(Option<String>);

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn take() -> Option<Saved> {
        Some(Saved(arboard::Clipboard::new().ok()?.get_text().ok()))
    }

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn put(saved: Saved) {
        if let (Some(t), Ok(mut c)) = (saved.0, arboard::Clipboard::new()) {
            let _ = c.set_text(t);
        }
    }
}

#[cfg(target_os = "macos")]
fn press_paste() -> Result<(), String> {
    use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    const KEY_V: u16 = 9;
    let src =
        CGEventSource::new(CGEventSourceStateID::HIDSystemState).map_err(|_| "event source")?;
    for down in [true, false] {
        let ev =
            CGEvent::new_keyboard_event(src.clone(), KEY_V, down).map_err(|_| "keyboard event")?;
        ev.set_flags(CGEventFlags::CGEventFlagCommand);
        ev.post(CGEventTapLocation::HID);
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn press_paste() -> Result<(), String> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let mut e = Enigo::new(&Settings::default()).map_err(|e| e.to_string())?;
    e.key(Key::Control, Direction::Press)
        .map_err(|e| e.to_string())?;
    let r = e
        .key(Key::Other(0x56), Direction::Click)
        .map_err(|e| e.to_string());
    let _ = e.key(Key::Control, Direction::Release);
    r
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn press_paste() -> Result<(), String> {
    Err("paste is not supported on this platform".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_whole_words() {
        let d = vec![DictEntry {
            from: "джипити".into(),
            to: "GPT".into(),
            learned: false,
        }];
        assert_eq!(
            apply_dictionary("Привет, Джипити работает", &d),
            "Привет, GPT работает"
        );
        assert_eq!(apply_dictionary("джипитишка", &d), "джипитишка");
    }
}

#[cfg(all(test, target_os = "macos"))]
mod snapshot_tests {
    use super::snapshot;
    use objc2_app_kit::NSPasteboard;
    use objc2_foundation::{NSData, NSString};

    /// Uses the real clipboard and puts the user's content back at the end: run on demand.
    #[test]
    #[ignore]
    fn picture_survives_a_text_paste() {
        let original = snapshot::take();
        let pb = NSPasteboard::generalPasteboard();
        let png = NSString::from_str("public.png");
        let bytes: Vec<u8> = (0..4096u32).map(|i| (i % 251) as u8).collect();
        pb.clearContents();
        pb.setData_forType(Some(&NSData::with_bytes(&bytes)), &png);

        let saved = snapshot::take().expect("picture is saved");
        arboard::Clipboard::new().unwrap().set_text("надиктованный текст").unwrap();
        snapshot::put(saved);
        let back = pb.dataForType(&png).map(|d| d.to_vec());

        if let Some(o) = original {
            snapshot::put(o);
        }
        assert_eq!(back.as_deref(), Some(bytes.as_slice()));
    }
}
