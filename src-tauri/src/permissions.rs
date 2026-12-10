use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionsStatus {
    pub microphone: &'static str,
    pub accessibility: bool,
    /// macOS "Input Monitoring": needed to see the hotkey
    pub input_monitoring: bool,
}

pub fn status() -> PermissionsStatus {
    PermissionsStatus {
        microphone: microphone(),
        accessibility: accessibility(false),
        #[cfg(target_os = "macos")]
        input_monitoring: crate::hotkey::macos_input_monitoring(),
        #[cfg(not(target_os = "macos"))]
        input_monitoring: true,
    }
}

pub fn open_settings(kind: &str) {
    #[cfg(target_os = "macos")]
    let url = match kind {
        "microphone" => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
        "input" => "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent",
        _ => "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility",
    };
    #[cfg(target_os = "windows")]
    let url = match kind {
        "microphone" => "ms-settings:privacy-microphone",
        _ => "ms-settings:easeofaccess",
    };
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let url = "";
    if url.is_empty() {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(url).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
}

/// Whether text may be pasted into other apps (Accessibility on macOS). `prompt` shows the system dialog.
#[cfg(target_os = "macos")]
pub fn accessibility(prompt: bool) -> bool {
    use core_foundation::base::TCFType;
    use core_foundation::boolean::CFBoolean;
    use core_foundation::dictionary::{CFDictionary, CFDictionaryRef};
    use core_foundation::string::CFString;
    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXIsProcessTrustedWithOptions(options: CFDictionaryRef) -> bool;
    }
    let key = CFString::new("AXTrustedCheckOptionPrompt");
    let val = if prompt {
        CFBoolean::true_value()
    } else {
        CFBoolean::false_value()
    };
    let dict = CFDictionary::from_CFType_pairs(&[(key.as_CFType(), val.as_CFType())]);
    unsafe { AXIsProcessTrustedWithOptions(dict.as_concrete_TypeRef()) }
}

#[cfg(not(target_os = "macos"))]
pub fn accessibility(_prompt: bool) -> bool {
    true
}

#[cfg(target_os = "macos")]
fn microphone() -> &'static str {
    use objc2::msg_send;
    use objc2::runtime::AnyClass;
    use objc2_foundation::NSString;
    #[link(name = "AVFoundation", kind = "framework")]
    unsafe extern "C" {}
    let Some(cls) = AnyClass::get(c"AVCaptureDevice") else {
        return "unknown";
    };
    let media = NSString::from_str("soun");
    let status: isize = unsafe { msg_send![cls, authorizationStatusForMediaType: &*media] };
    match status {
        3 => "granted",
        1 | 2 => "denied",
        _ => "unknown",
    }
}

#[cfg(not(target_os = "macos"))]
fn microphone() -> &'static str {
    "unknown"
}
