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

fn is_dictt(id: &str) -> bool {
    id == "by.ivan.dictt" || id == "dictt.exe"
}

#[cfg(target_os = "macos")]
mod os {
    use super::App;
    use objc2_app_kit::{NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};

    fn app(a: &NSRunningApplication) -> Option<App> {
        let id = a.bundleIdentifier()?.to_string();
        let name = a.localizedName().map_or_else(|| id.clone(), |n| n.to_string());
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
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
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
            let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok();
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
            Some(App { id: file.to_lowercase(), name })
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
