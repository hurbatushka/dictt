//! Submit edits as one batch with held modifiers released.
//! SendInput preserves existing keyboard state; otherwise a held Win/Ctrl/Alt/AltGr
//! can turn a text correction, newline or tab into a shell/application shortcut.
//! Released modifiers are intentionally not re-pressed: re-pressing a held hotkey
//! (especially AltGr, which Windows represents as fake LCtrl + RAlt) races with
//! physical key-up and leaves modifiers stuck down system-wide.
use std::sync::{Mutex, MutexGuard};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput, VIRTUAL_KEY,
};

static INPUT_LOCK: Mutex<()> = Mutex::new(());

pub(crate) fn poll_guard() -> Option<MutexGuard<'static, ()>> {
    INPUT_LOCK.try_lock().ok()
}

// Let the hotkey listener distinguish temporary releases from physical key-up.
pub(crate) const INPUT_TAG: usize = 0x44494354;
pub(crate) const MODIFIER_TAG: usize = INPUT_TAG + 1;
const MODIFIERS: [u16; 8] = [0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0x5B, 0x5C];

pub(crate) fn is_modifier(code: u32) -> bool {
    MODIFIERS.contains(&(code as u16))
}

fn key(vk: u16, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(vk),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: INPUT_TAG,
            },
        },
    }
}

fn virtual_key(vk: u16, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if matches!(vk, 0xA3 | 0xA5 | 0x5B | 0x5C) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    key(vk, 0, flags)
}

fn click(inputs: &mut Vec<INPUT>, vk: u16) {
    inputs.extend([virtual_key(vk, false), virtual_key(vk, true)]);
}

fn protect(held: &[u16], edit: impl FnOnce(&mut Vec<INPUT>)) -> Vec<INPUT> {
    let mut inputs = Vec::new();
    let menu = held
        .iter()
        .any(|vk| matches!(vk, 0xA4 | 0xA5 | 0x5B | 0x5C));
    if menu {
        click(&mut inputs, 0xE8); // unassigned key prevents Start / Alt menu on release
    }
    for &vk in held {
        let mut input = virtual_key(vk, true);
        input.Anonymous.ki.dwExtraInfo = MODIFIER_TAG;
        inputs.push(input);
    }
    edit(&mut inputs);
    inputs
}

fn edit(inputs: &mut Vec<INPUT>, erase: usize, text: &str) {
    for _ in 0..erase {
        click(inputs, 0x08);
    }
    for c in text.chars() {
        match c {
            '\r' => (),
            '\n' => click(inputs, 0x0D),
            '\t' => click(inputs, 0x09),
            _ => {
                let mut buf = [0; 2];
                for &unit in c.encode_utf16(&mut buf).iter() {
                    inputs.extend([
                        key(0, unit, KEYEVENTF_UNICODE),
                        key(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP),
                    ]);
                }
            }
        }
    }
}

fn send(edit: impl FnOnce(&mut Vec<INPUT>)) -> Result<(), String> {
    let _lock = INPUT_LOCK.lock().map_err(|e| e.to_string())?;
    let held: Vec<u16> = MODIFIERS
        .into_iter()
        .filter(|&vk| unsafe { GetAsyncKeyState(vk as i32) } < 0)
        .collect();
    let inputs = protect(&held, edit);
    if inputs.is_empty() {
        return Ok(());
    }
    // One SendInput call: physical keys cannot interleave with release/edit/restore.
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) } as usize;
    if sent != inputs.len() {
        return Err(format!(
            "keyboard input: sent {sent}/{} events: {}",
            inputs.len(),
            windows::core::Error::from_win32()
        ));
    }
    Ok(())
}

pub fn replace(erase: usize, text: &str) -> Result<(), String> {
    if text.contains('\0') {
        return Err("text contains a null character".into());
    }
    if erase == 0 && text.is_empty() {
        return Ok(());
    }
    send(|inputs| edit(inputs, erase, text))
}

pub fn paste() -> Result<(), String> {
    send(|inputs| {
        inputs.push(virtual_key(0xA2, false));
        click(inputs, 0x56);
        inputs.push(virtual_key(0xA2, true));
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_hotkey_cannot_turn_edits_into_shortcuts() {
        let held = [0xA2, 0x5B];
        let inputs = protect(&held, |inputs| edit(inputs, 2, "я\t\n🙂"));
        let mut down = held.to_vec();
        let mut text_units = Vec::new();
        for input in inputs {
            let k = unsafe { input.Anonymous.ki };
            assert!(matches!(k.dwExtraInfo, INPUT_TAG | MODIFIER_TAG));
            let up = k.dwFlags.contains(KEYEVENTF_KEYUP);
            if MODIFIERS.contains(&k.wVk.0) {
                if up {
                    down.retain(|&vk| vk != k.wVk.0);
                } else {
                    down.push(k.wVk.0);
                }
            } else if k.wVk.0 != 0xE8 {
                assert!(down.is_empty(), "edit was sent with held modifiers");
                if k.dwFlags.contains(KEYEVENTF_UNICODE) && !up {
                    assert_eq!(k.wVk.0, 0);
                    text_units.push(k.wScan);
                }
            }
        }
        assert!(down.is_empty(), "held modifiers must stay released after edit");
        assert_eq!(String::from_utf16(&text_units).unwrap(), "я🙂");
    }

    #[test]
    fn altgr_modifiers_are_released_and_not_repressed() {
        let held = [0xA2, 0xA5];
        let inputs = protect(&held, |inputs| edit(inputs, 0, "ok"));
        let modifier_events: Vec<(u16, bool)> = inputs
            .iter()
            .map(|i| unsafe { i.Anonymous.ki })
            .filter(|k| MODIFIERS.contains(&k.wVk.0))
            .map(|k| (k.wVk.0, k.dwFlags.contains(KEYEVENTF_KEYUP)))
            .collect();
        assert_eq!(modifier_events, vec![(0xA2, true), (0xA5, true)]);
    }

    #[test]
    fn newline_and_tab_are_sent_once() {
        let inputs = protect(&[], |inputs| edit(inputs, 0, "\t\r\n"));
        let keys: Vec<u16> = inputs
            .iter()
            .map(|i| unsafe { i.Anonymous.ki.wVk.0 })
            .collect();
        assert_eq!(keys, [0x09, 0x09, 0x0D, 0x0D]);
    }
}
