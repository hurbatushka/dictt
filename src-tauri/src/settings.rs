use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Hotkey {
    /// The main key: the hotkey fires when it goes down while every key of `mods` is held.
    pub code: u32,
    pub label: String,
    /// Keys held together with `code` (Ctrl, Shift…); empty = a single key.
    #[serde(default)]
    pub mods: Vec<u32>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Hold,
    Tap,
    Both,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Position {
    Bottom,
    Top,
    Notch,
    Island,
    Cursor,
    Corner,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Background {
    Dark,
    Glass,
    None,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Indicator {
    pub position: Position,
    pub look: String,
    pub color: String,
    pub background: Background,
    pub opacity: u32,
    /// macOS: where to show the indicator over full-screen apps: same|notch|island|top|cursor|hidden
    pub fullscreen: String,
    /// style of the screen-edge glow: aura|comet|halo|mist
    pub edge: String,
}

impl Default for Indicator {
    fn default() -> Self {
        Self {
            position: Position::Bottom,
            look: "bars".into(),
            color: "white".into(),
            background: Background::Glass,
            opacity: 45,
            fullscreen: "same".into(),
            edge: "aura".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DictEntry {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub learned: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub hotkey: Hotkey,
    pub mode: Mode,
    pub double_tap_ms: u32,
    pub esc_cancels: bool,
    pub sounds: bool,
    pub restore_clipboard: bool,
    pub show_in_dock: bool,
    pub indicator: Indicator,
    pub language: String,
    /// Dictation recognizer: empty is tinyasr, otherwise a GigaAM model id from `gigaam::CATALOG`.
    pub recognizer: String,
    /// Empty selects the system default input device.
    pub microphone: String,
    /// Offer a dictionary entry when the user corrects a word after insertion.
    pub learn: bool,
    pub dictionary: Vec<DictEntry>,
    pub auto_update: bool,
    pub launch_at_login: bool,
    /// Type text into the field while speaking and fix the tail as recognition refines.
    pub live_typing: bool,
    pub ai: crate::ai::AiSettings,
    /// Keep a history of dictated phrases.
    pub history_enabled: bool,
    /// Keep a history of text the user copies (not dictt's own paste).
    pub clipboard_history: bool,
    pub meetings: Meetings,
    /// The first-run setup (permissions, a test dictation) is done or skipped.
    pub onboarded: bool,
    pub subtitles: crate::subtitles::SubtitleSettings,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Meetings {
    /// Where the .md files go; empty = Documents/dictt/Встречи.
    pub folder: String,
    /// Also record what the computer plays (the other people on a call).
    pub system_audio: bool,
    /// Add an AI summary (decisions, tasks) when the meeting ends.
    pub summary: bool,
    /// The user has seen the note about telling the others they are recorded.
    pub consent_seen: bool,
}

impl Default for Meetings {
    fn default() -> Self {
        Self {
            folder: String::new(),
            system_audio: true,
            summary: true,
            consent_seen: false,
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: default_hotkey(),
            mode: Mode::Both,
            double_tap_ms: 350,
            esc_cancels: true,
            sounds: false,
            restore_clipboard: true,
            show_in_dock: false,
            indicator: Indicator::default(),
            language: "ru".into(),
            recognizer: String::new(),
            microphone: String::new(),
            learn: true,
            dictionary: vec![],
            auto_update: true,
            launch_at_login: true,
            live_typing: true,
            ai: Default::default(),
            history_enabled: true,
            clipboard_history: true,
            meetings: Meetings::default(),
            onboarded: false,
            subtitles: Default::default(),
        }
    }
}

#[cfg(target_os = "macos")]
pub fn default_hotkey() -> Hotkey {
    Hotkey {
        code: 61,
        label: "Правый ⌥ Option".into(),
        mods: vec![],
    }
}

#[cfg(not(target_os = "macos"))]
pub fn default_hotkey() -> Hotkey {
    Hotkey {
        code: 0xA5,
        label: "Правый Alt".into(),
        mods: vec![],
    }
}

pub struct SettingsState(pub Mutex<Settings>);

pub fn current(app: &AppHandle) -> Settings {
    match app.try_state::<SettingsState>() {
        Some(s) => s.0.lock().map(|g| g.clone()).unwrap_or_default(),
        None => Settings::default(),
    }
}

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|d| d.join("settings.json"))
}

/// Returns the settings and whether the file existed.
pub fn load(app: &AppHandle) -> (Settings, bool) {
    let Some(p) = path(app) else {
        return (Settings::default(), false);
    };
    match std::fs::read_to_string(&p) {
        Ok(text) => match serde_json::from_str::<Settings>(&text) {
            // people who used dictt before the first-run setup existed have set it up already
            Ok(mut s) => {
                if !text.contains("\"onboarded\"") {
                    s.onboarded = true;
                }
                (s, true)
            }
            Err(e) => {
                log::warn!("settings.json is invalid, using defaults: {e}");
                // the file exists, so dictt was set up before: no first-run screen again
                let s = Settings { onboarded: true, ..Settings::default() };
                (s, true)
            }
        },
        Err(_) => (Settings::default(), false),
    }
}

pub fn save(app: &AppHandle, s: &Settings) -> Result<(), String> {
    let p = path(app).ok_or("no config dir")?;
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(s).map_err(|e| e.to_string())?;
    std::fs::write(p, json).map_err(|e| e.to_string())
}
