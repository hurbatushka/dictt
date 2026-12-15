//! The «Звук в начале и в конце» setting: a short system sound when recording starts and stops.

#[derive(Clone, Copy)]
pub enum Cue {
    Start,
    Stop,
}

pub fn play(app: &tauri::AppHandle, cue: Cue) {
    if crate::settings::current(app).sounds {
        os::play(cue);
    }
}

#[cfg(target_os = "macos")]
mod os {
    use super::Cue;

    pub fn play(cue: Cue) {
        let name = match cue {
            Cue::Start => "Tink",
            Cue::Stop => "Pop",
        };
        // afplay returns at once with the sound playing on its own: nothing here waits for it
        let _ = std::process::Command::new("/usr/bin/afplay")
            .args(["-v", "0.5", &format!("/System/Library/Sounds/{name}.aiff")])
            .spawn();
    }
}

#[cfg(target_os = "windows")]
mod os {
    use super::Cue;
    use windows::Win32::System::Diagnostics::Debug::MessageBeep;
    use windows::Win32::UI::WindowsAndMessaging::{MB_ICONASTERISK, MB_OK};

    pub fn play(cue: Cue) {
        let kind = match cue {
            Cue::Start => MB_OK,
            Cue::Stop => MB_ICONASTERISK,
        };
        // MessageBeep queues the system sound and returns
        let _ = unsafe { MessageBeep(kind) };
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod os {
    pub fn play(_cue: super::Cue) {}
}
