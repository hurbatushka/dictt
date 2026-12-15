#[allow(dead_code)]
#[cfg(target_os = "windows")]
#[path = "../src/hotkey/windows.rs"]
mod keyboard;

#[allow(dead_code)]
#[cfg(target_os = "windows")]
#[path = "../src/windows_input.rs"]
mod windows_input;

#[cfg(target_os = "windows")]
fn is_hotkey(_: u32) -> bool {
    false
}

#[cfg(target_os = "windows")]
fn poll_keys() -> Vec<u32> {
    vec![0xA2, 0xA3, 0x5B, 0x5C]
}

#[cfg(not(target_os = "windows"))]
fn main() {
    println!("This keyboard diagnostic is for Windows.");
}

#[cfg(target_os = "windows")]
fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    keyboard::spawn(|code, down| {
        if keyboard::is_modifier(code) {
            println!("modifier code={code} down={down}");
        }
    });
    std::thread::sleep(std::time::Duration::from_secs(2));
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
        VIRTUAL_KEY,
    };
    let key = |flags| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0xE8),
                dwFlags: flags,
                ..Default::default()
            },
        },
    };
    let inputs = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    println!("no-op diagnostic inputs sent: {}", unsafe {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32)
    });
    std::thread::sleep(std::time::Duration::from_secs(10));
}
