//! Which app the user is typing in, so the AI mode can differ per app (Mail, Telegram, Cursor).
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct App {
    /// macOS bundle id (com.apple.mail) or Windows exe file name, lowercase (telegram.exe)
    pub id: String,
    pub name: String,
}

/// Apps with windows, for picking one in settings: sorted by name, dictt left out.
pub fn running() -> Vec<App> {
    let mut list: Vec<App> = vec![];
    for a in os::running() {
        if !list.iter().any(|x| x.id == a.id) && !is_dictt(&a.id) {
            list.push(a);
        }
    }
    list.sort_by_key(|a| a.name.to_lowercase());
    list
}

pub fn frontmost() -> Option<App> {
    os::frontmost()
}

/// An app from a file the user picked or dropped: a macOS .app, a Windows .exe or its shortcut.
pub fn from_path(path: &str) -> Option<App> {
    let path = path.trim_end_matches(['/', '\\']);
    let lower = path.to_lowercase();
    let file = path.rsplit(['/', '\\']).next()?;
    let stem = |ext: &str| file[..file.len() - ext.len()].to_string();
    if lower.ends_with(".app") {
        let id = bundle_id(path)?;
        return (!is_dictt(&id)).then(|| App { id, name: stem(".app") });
    }
    if lower.ends_with(".exe") {
        let id = file.to_lowercase();
        return (!is_dictt(&id)).then(|| App { id, name: stem(".exe") });
    }
    if lower.ends_with(".lnk") {
        let target = shortcut_target(path)?;
        return target.to_lowercase().ends_with(".exe").then(|| from_path(&target)).flatten();
    }
    None
}

/// CFBundleIdentifier from an app's Info.plist (binary or XML: plutil reads both).
fn bundle_id(app: &str) -> Option<String> {
    let out = std::process::Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleIdentifier", "raw", "-o", "-"])
        .arg(format!("{app}/Contents/Info.plist"))
        .output()
        .ok()?;
    let id = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !id.is_empty()).then_some(id)
}

/// Where a Windows shortcut (.lnk, e.g. from the Start menu) points.
#[cfg(target_os = "windows")]
fn shortcut_target(lnk: &str) -> Option<String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // the path goes in through the environment, never into the script text
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(New-Object -ComObject WScript.Shell).CreateShortcut($env:DICTT_LNK).TargetPath",
        ])
        .env("DICTT_LNK", lnk)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!t.is_empty()).then_some(t)
}

#[cfg(not(target_os = "windows"))]
fn shortcut_target(_lnk: &str) -> Option<String> {
    None
}

/// macOS: the system «Choose Application» dialog; None when cancelled.
#[cfg(target_os = "macos")]
pub fn choose() -> Option<App> {
    let out = std::process::Command::new("/usr/bin/osascript")
        .args([
            "-e",
            "POSIX path of (choose application with prompt \"Программа для своего режима ИИ\" as alias)",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    from_path(String::from_utf8_lossy(&out.stdout).trim())
}

#[cfg(not(target_os = "macos"))]
pub fn choose() -> Option<App> {
    None
}

fn is_dictt(id: &str) -> bool {
    id == "by.ivan.dictt" || id == "dictt.exe"
}

#[cfg(target_os = "macos")]
mod os {
    use super::App;
    use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};

    fn app(a: &NSRunningApplication) -> Option<App> {
        let id = a.bundleIdentifier()?.to_string();
        let name = a
            .localizedName()
            .map_or_else(|| id.clone(), |n| n.to_string());
        Some(App { id, name })
    }

    // both calls are documented as safe from background threads
    pub fn frontmost() -> Option<App> {
        let a = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        app(&a)
    }

    pub fn running() -> Vec<App> {
        NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|a| a.activationPolicy() == NSApplicationActivationPolicy::Regular)
            .filter_map(|a| app(&a))
            .collect()
    }
}

#[cfg(target_os = "windows")]
mod os {
    use super::App;
    use windows::Win32::Foundation::{BOOL, CloseHandle, HWND, LPARAM};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GW_OWNER, GWL_EXSTYLE, GetForegroundWindow, GetWindow, GetWindowLongW,
        GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
    };
    use windows::core::PWSTR;

    /// The exe behind a window: «Telegram.exe» → id telegram.exe, name Telegram.
    fn exe_of(hwnd: HWND) -> Option<App> {
        let mut pid = 0u32;
        // SAFETY: plain Win32 calls; the process handle is closed below.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == 0 {
                return None;
            }
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(
                h,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut len,
            )
            .is_ok();
            let _ = CloseHandle(h);
            if !ok {
                return None;
            }
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            let file = path.rsplit(['\\', '/']).next()?.to_string();
            let name = match file.len().checked_sub(4) {
                Some(i) if file[i..].eq_ignore_ascii_case(".exe") => file[..i].to_string(),
                _ => file.clone(),
            };
            Some(App {
                id: file.to_lowercase(),
                name,
            })
        }
    }

    pub fn frontmost() -> Option<App> {
        let h = unsafe { GetForegroundWindow() };
        if h.0.is_null() { None } else { exe_of(h) }
    }

    unsafe extern "system" fn each(h: HWND, list: LPARAM) -> BOOL {
        // SAFETY: LPARAM is the &mut Vec passed to EnumWindows below, alive during the call.
        let list = unsafe { &mut *(list.0 as *mut Vec<HWND>) };
        list.push(h);
        BOOL(1)
    }

    /// Top-level windows a user would call an app: visible, titled, not owned, not tool windows.
    pub fn running() -> Vec<App> {
        let mut all: Vec<HWND> = vec![];
        // SAFETY: the callback only pushes into `all`, which outlives the call.
        unsafe {
            let _ = EnumWindows(Some(each), LPARAM(&mut all as *mut Vec<HWND> as isize));
        }
        all.into_iter()
            .filter(|&h| unsafe {
                IsWindowVisible(h).as_bool()
                    && GetWindowTextLengthW(h) > 0
                    && GetWindow(h, GW_OWNER).map_or(true, |o| o.0.is_null())
                    && (GetWindowLongW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0) == 0
            })
            .filter_map(exe_of)
            .filter(|a| a.id != "applicationframehost.exe" && a.id != "explorer.exe")
            .collect()
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod os {
    use super::App;
    pub fn frontmost() -> Option<App> {
        None
    }
    pub fn running() -> Vec<App> {
        vec![]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_exe_from_a_path() {
        assert_eq!(
            from_path(r"C:\Users\me\AppData\Roaming\Telegram Desktop\Telegram.exe"),
            Some(App { id: "telegram.exe".into(), name: "Telegram".into() })
        );
        assert_eq!(from_path(r"C:\Program Files\dictt\dictt.exe"), None);
        assert_eq!(from_path("/tmp/notes.txt"), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_app_from_a_path() {
        assert_eq!(
            from_path("/System/Applications/Calculator.app/"),
            Some(App { id: "com.apple.calculator".into(), name: "Calculator".into() })
        );
    }
}
