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

/// Puts `text` on the clipboard, presses the paste shortcut, restores the old clipboard after 400 ms.
pub fn paste(text: &str, restore: bool) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    let old = if restore { cb.get_text().ok() } else { None };
    // dictt's own writes must not show up in the history of what the user copied
    crate::clipboard::mark_own(text);
    if let Some(o) = &old {
        crate::clipboard::mark_own(o);
    }
    cb.set_text(text.to_string()).map_err(|e| e.to_string())?;
    std::thread::sleep(Duration::from_millis(60));
    let result = press_paste();
    if let Some(old) = old {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(400));
            if let Ok(mut c) = arboard::Clipboard::new() {
                let _ = c.set_text(old);
            }
        });
    }
    result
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
