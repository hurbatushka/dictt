//! WH_KEYBOARD_LL hook on its own thread with a message loop.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HHOOK, KBDLLHOOKSTRUCT, MSG, SetTimer,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER,
};

type Callback = Box<dyn Fn(u32, bool) + Send + Sync>;
static CALLBACK: OnceLock<Callback> = OnceLock::new();
/// Logged once, so the log shows whether the hook ever gets keys.
static ALIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static KEYS: [KeyState; 256] = [const { KeyState::new() }; 256];
static FALLBACK_USED: AtomicBool = AtomicBool::new(false);

struct KeyState {
    down: AtomicBool,
    injected: AtomicBool,
    suspended: AtomicBool,
}

impl KeyState {
    const fn new() -> Self {
        Self {
            down: AtomicBool::new(false),
            injected: AtomicBool::new(false),
            suspended: AtomicBool::new(false),
        }
    }

    fn physical(&self, down: bool) -> bool {
        self.suspended.store(false, Ordering::Relaxed);
        self.down.swap(down, Ordering::Relaxed) != down
    }

    fn poll(&self, down: bool) -> bool {
        if self.suspended.load(Ordering::Relaxed) {
            // Recover even if Windows dropped the hook before the restore event.
            if down == self.down.load(Ordering::Relaxed) {
                self.suspended.store(false, Ordering::Relaxed);
            }
            return false;
        }
        if self.injected.load(Ordering::Relaxed) {
            if !down {
                self.injected.store(false, Ordering::Relaxed);
            }
            return false;
        }
        self.physical(down)
    }
}

fn emit(code: u32, down: bool) {
    if let Some(cb) = CALLBACK.get() {
        cb(code, down);
    }
}

fn poll_keys() {
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    let Some(_input_guard) = crate::windows_input::poll_guard() else {
        return;
    };
    let mut changes = Vec::new();
    for code in super::poll_keys() {
        let Some(key) = KEYS.get(code as usize) else {
            continue;
        };
        let down = unsafe { GetAsyncKeyState(code as i32) } < 0;
        if key.poll(down) {
            changes.push((code, down));
        }
    }
    // Releases must clear stale modifiers first. For simultaneous presses,
    // modifiers precede the main letter, even when both changed between ticks.
    changes.sort_by_key(|(code, down)| (*down, !is_modifier(*code), *code));
    for (code, down) in changes {
        if !FALLBACK_USED.swap(true, Ordering::Relaxed) {
            log::info!("keyboard: using key-state fallback for missed hook events");
        }
        if down && matches!(code, 0xA4 | 0xA5 | 0x5B | 0x5C) && super::is_hotkey(code) {
            mask_menu();
        }
        emit(code, down);
    }
}

unsafe extern "system" fn hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if !ALIVE.swap(true, std::sync::atomic::Ordering::Relaxed) {
            log::info!(
                "keyboard hook: first event received (flags=0x{:x})",
                info.flags.0
            );
        }
        // skip keys typed by programs (dictt's own text insertion) and the fake
        // Left Ctrl that Windows sends with Right Alt (AltGr) on many layouts
        let injected = info.flags.0 & 0x10 != 0; // LLKHF_INJECTED
        let altgr_ctrl = info.vkCode == 0xA2 && info.scanCode & 0x200 != 0;
        let down = match wparam.0 as u32 {
            WM_KEYDOWN | WM_SYSKEYDOWN => Some(true),
            WM_KEYUP | WM_SYSKEYUP => Some(false),
            _ => None,
        };
        if injected || altgr_ctrl {
            if let (Some(key), Some(down)) = (KEYS.get(info.vkCode as usize), down) {
                if injected
                    && info.dwExtraInfo == crate::windows_input::MODIFIER_TAG
                    && crate::windows_input::is_modifier(info.vkCode)
                {
                    // This batch temporarily releases and restores held modifiers.
                    // Preserve physical hotkey state until the real release arrives.
                    key.suspended.store(!down, Ordering::Relaxed);
                } else {
                    key.injected.store(down, Ordering::Relaxed);
                }
            }
            return unsafe { CallNextHookEx(None, code, wparam, lparam) };
        }
        // Alt or Win pressed alone opens the app menu / Start on release, and the paste
        // then lands there. A masked no-op key while it is held cancels that (as AutoHotkey does).
        if down == Some(true)
            && matches!(info.vkCode, 0xA4 | 0xA5 | 0x5B | 0x5C)
            && super::is_hotkey(info.vkCode)
        {
            mask_menu();
        }
        if let (Some(down), Some(key)) = (down, KEYS.get(info.vkCode as usize))
            && key.physical(down)
        {
            emit(info.vkCode, down);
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

/// Windows 11 throttles background processes (EcoQoS). The low-level hook then answers too
/// late, and Windows silently removes it: the hotkey worked only while the window was open.
fn no_throttling() {
    use windows::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentThread, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE,
        ProcessPowerThrottling, SetProcessInformation, SetThreadPriority,
        THREAD_PRIORITY_TIME_CRITICAL,
    };
    let state = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        StateMask: 0,
    };
    unsafe {
        if let Err(e) = SetProcessInformation(
            GetCurrentProcess(),
            ProcessPowerThrottling,
            &state as *const _ as *const std::ffi::c_void,
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        ) {
            log::warn!("power throttling opt-out failed: {e}");
        }
        if let Err(e) = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_TIME_CRITICAL) {
            log::warn!("hook thread priority failed: {e}");
        }
    }
}

fn install() -> Option<HHOOK> {
    let module: HINSTANCE = unsafe { GetModuleHandleW(None) }
        .map(HINSTANCE::from)
        .unwrap_or_default();
    match unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook), module, 0) } {
        Ok(h) => Some(h),
        Err(e) => {
            log::error!("SetWindowsHookExW failed: {e}");
            None
        }
    }
}

/// How often the hook is put back: Windows may drop it without telling (timeouts, sleep).
const REHOOK_MS: u32 = 15_000;
const POLL_MS: u32 = 10;

pub fn spawn(on_key: impl Fn(u32, bool) + Send + Sync + 'static) {
    let _ = CALLBACK.set(Box::new(on_key));
    let result = std::thread::Builder::new()
        .name("dictt-hotkey".into())
        .spawn(|| unsafe {
            no_throttling();
            let mut hook_handle = install();
            log::info!("keyboard hook installed: {}", hook_handle.is_some());
            let rehook_timer = SetTimer(None, 0, REHOOK_MS, None);
            if rehook_timer == 0 {
                log::error!(
                    "keyboard hook: recovery timer failed: {}",
                    windows::core::Error::from_win32()
                );
            }
            let poll_timer = SetTimer(None, 0, POLL_MS, None);
            if poll_timer == 0 {
                log::error!(
                    "keyboard: key-state timer failed: {}",
                    windows::core::Error::from_win32()
                );
            }
            let mut msg = MSG::default();
            loop {
                let result = GetMessageW(&mut msg, None, 0, 0).0;
                if result <= 0 {
                    if result == -1 {
                        log::error!(
                            "keyboard hook: message loop failed: {}",
                            windows::core::Error::from_win32()
                        );
                    } else {
                        log::warn!("keyboard hook: message loop stopped");
                    }
                    break;
                }
                if msg.message == WM_TIMER {
                    if msg.wParam.0 == poll_timer {
                        poll_keys();
                        continue;
                    }
                    if msg.wParam.0 != rehook_timer {
                        continue;
                    }
                    // fresh hook first, then the old one: no gap without a hook
                    if let Some(new) = install()
                        && let Some(old) = hook_handle.replace(new)
                    {
                        let _ = UnhookWindowsHookEx(old);
                    }
                    continue;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if let Some(h) = hook_handle {
                let _ = UnhookWindowsHookEx(h);
            }
        });
    if let Err(e) = result {
        log::error!("keyboard hook: cannot start listener thread: {e}");
    }
}

pub fn is_modifier(code: u32) -> bool {
    matches!(code, 0xA0..=0xA5 | 0x5B | 0x5C | 0x10..=0x12)
}

pub fn family(code: u32) -> u32 {
    match code {
        0xA3 => 0xA2,
        0xA1 => 0xA0,
        0xA5 => 0xA4,
        0x5C => 0x5B,
        c => c,
    }
}

/// Short name for a key inside a combination: "Ctrl", "Shift", "D".
pub fn short_label(code: u32) -> String {
    match family(code) {
        0xA2 => "Ctrl".into(),
        0xA0 => "Shift".into(),
        0xA4 => "Alt".into(),
        0x5B => "Win".into(),
        _ => label(code),
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_modifier_release_does_not_stop_hold_dictation() {
        let key = KeyState::new();
        assert!(key.physical(true));
        key.suspended.store(true, Ordering::Relaxed);
        assert!(!key.poll(false));
        assert!(!key.poll(true));
        assert!(!key.suspended.load(Ordering::Relaxed));
        assert!(key.physical(false));
    }

    #[test]
    fn polling_recovers_a_missing_press_and_release() {
        let key = KeyState::new();
        assert!(key.poll(true));
        assert!(!key.poll(true));
        assert!(key.poll(false));
        assert!(!key.poll(false));
    }

    #[test]
    fn hook_and_polling_do_not_duplicate_events() {
        let key = KeyState::new();
        assert!(key.physical(true));
        assert!(!key.poll(true));
        assert!(key.poll(false));
        assert!(!key.physical(false));
    }

    #[test]
    fn polling_ignores_synthetic_paste_modifier() {
        let key = KeyState::new();
        key.injected.store(true, Ordering::Relaxed);
        assert!(!key.poll(true));
        key.injected.store(false, Ordering::Relaxed);
        assert!(!key.poll(false));
        assert!(key.poll(true), "the next physical press must still work");
    }
}
