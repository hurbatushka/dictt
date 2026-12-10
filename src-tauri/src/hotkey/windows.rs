//! WH_KEYBOARD_LL hook on its own thread with a message loop.
use std::sync::OnceLock;
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KBDLLHOOKSTRUCT, MSG, SetWindowsHookExW,
    TranslateMessage, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

type Callback = Box<dyn Fn(u32, bool) + Send + Sync>;
static CALLBACK: OnceLock<Callback> = OnceLock::new();

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        // skip keys typed by programs (dictt's own text insertion) and the fake
        // Left Ctrl that Windows sends with Right Alt (AltGr) on many layouts
        let injected = info.flags.0 & 0x10 != 0; // LLKHF_INJECTED
        let altgr_ctrl = info.vkCode == 0xA2 && info.scanCode & 0x200 != 0;
        if injected || altgr_ctrl {
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }
        let down = match wparam.0 as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        // Alt or Win pressed alone opens the app menu / Start on release, and the paste
        // then lands there. A masked no-op key while it is held cancels that (as AutoHotkey does).
        if down == Some(true)
            && matches!(info.vkCode, 0xA4 | 0xA5 | 0x5B | 0x5C)
            && super::is_hotkey(info.vkCode)
        {
            mask_menu();
        }
        if let (Some(down), Some(cb)) = (down, CALLBACK.get()) {
            cb(info.vkCode, down);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn mask_menu() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
        VIRTUAL_KEY,
    };
    // 0xE8 is unassigned: no app reacts to it
    let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0xE8),
                wScan: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let inputs = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
}

pub fn spawn(on_key: impl Fn(u32, bool) + Send + Sync + 'static) {
    let _ = CALLBACK.set(Box::new(on_key));
    let _ = std::thread::Builder::new()
        .name("dictt-hotkey".into())
        .spawn(|| unsafe {
            let module: HINSTANCE = GetModuleHandleW(None)
                .map(HINSTANCE::from)
                .unwrap_or_default();
            if SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), module, 0).is_err() {
                log::error!("SetWindowsHookExW failed");
                return;
            }
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        });
}

pub fn label(code: u32) -> String {
    match code {
        0xA5 => "Правый Alt".into(),
        0xA4 => "Левый Alt".into(),
        0xA3 => "Правый Ctrl".into(),
        0xA2 => "Левый Ctrl".into(),
        0xA1 => "Правый Shift".into(),
        0xA0 => "Левый Shift".into(),
        0x5B => "Левый Win".into(),
        0x5C => "Правый Win".into(),
        0x14 => "Caps Lock".into(),
        0x20 => "Пробел".into(),
        0x1B => "Esc".into(),
        0x70..=0x87 => format!("F{}", code - 0x6F),
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(code).map(String::from).unwrap_or_default(),
        _ => format!("Клавиша {code}"),
    }
}
