//! Dictation history: newest first, capped, kept in memory and mirrored to `history.json`.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const LIMIT: usize = 1000;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: u64,
    pub at: u64,
    pub text: String,
}

#[derive(Default)]
pub struct HistoryState {
    items: Mutex<Vec<Entry>>,
    /// Serializes file writes so an older snapshot never overwrites a newer one.
    io: Mutex<()>,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|d| d.join("history.json"))
}

/// Loads the file into a fresh state. Missing or corrupt file gives an empty list.
pub fn load(app: &AppHandle) -> HistoryState {
    let mut items: Vec<Entry> = Vec::new();
    if let Some(p) = path(app)
        && let Ok(text) = std::fs::read_to_string(&p)
    {
        match serde_json::from_str(&text) {
            Ok(v) => items = v,
            Err(e) => log::warn!("history.json is invalid, starting empty: {e}"),
        }
    }
    items.truncate(LIMIT);
    HistoryState {
        items: Mutex::new(items),
        io: Mutex::new(()),
    }
}

fn state(app: &AppHandle) -> tauri::State<'_, HistoryState> {
    app.state::<HistoryState>()
}

fn lock(s: &HistoryState) -> std::sync::MutexGuard<'_, Vec<Entry>> {
    s.items.lock().unwrap_or_else(|e| e.into_inner())
}

/// Writes the current list on a background thread.
fn persist(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(p) = path(&app) else { return };
        let s = state(&app);
        let _io = s.io.lock().unwrap_or_else(|e| e.into_inner());
        let json = match serde_json::to_string(&*lock(&s)) {
            Ok(j) => j,
            Err(e) => return log::warn!("history serialize failed: {e}"),
        };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = p.with_extension("json.tmp");
        if let Err(e) = std::fs::write(&tmp, json).and_then(|_| std::fs::rename(&tmp, &p)) {
            log::warn!("history write failed: {e}");
        }
    });
}

pub fn list(app: &AppHandle) -> Vec<Entry> {
    lock(&state(app)).clone()
}

pub fn add(app: &AppHandle, text: &str) -> Entry {
    let entry = {
        let s = state(app);
        let mut items = lock(&s);
        let at = now_ms();
        let id = items.first().map_or(at, |e| at.max(e.id + 1));
        let entry = Entry {
            id,
            at,
            text: text.to_string(),
        };
        items.insert(0, entry.clone());
        items.truncate(LIMIT);
        entry
    };
    persist(app);
    entry
}

pub fn delete(app: &AppHandle, id: u64) {
    lock(&state(app)).retain(|e| e.id != id);
    persist(app);
}

pub fn clear(app: &AppHandle) {
    lock(&state(app)).clear();
    persist(app);
}
