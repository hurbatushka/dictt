//! Two histories, newest first, capped, kept in memory and mirrored to disk:
//! what was dictated (`history.json`) and what the user copied (`clipboard.json`).
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

/// Which list: dictated text or text the user copied.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Default)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Dictated,
    Copied,
}

impl Kind {
    fn file(self) -> &'static str {
        match self {
            Kind::Dictated => "history.json",
            Kind::Copied => "clipboard.json",
        }
    }

    fn limit(self) -> usize {
        match self {
            Kind::Dictated => 5000,
            Kind::Copied => 2000,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: u64,
    pub at: u64,
    pub text: String,
}

#[derive(Default)]
struct Store {
    items: Mutex<Vec<Entry>>,
    /// Serializes file writes so an older snapshot never overwrites a newer one.
    io: Mutex<()>,
}

#[derive(Default)]
pub struct HistoryState {
    dictated: Store,
    copied: Store,
}

impl HistoryState {
    fn get(&self, kind: Kind) -> &Store {
        match kind {
            Kind::Dictated => &self.dictated,
            Kind::Copied => &self.copied,
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn path(app: &AppHandle, kind: Kind) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join(kind.file()))
}

fn load_one(app: &AppHandle, kind: Kind) -> Store {
    let mut items: Vec<Entry> = Vec::new();
    if let Some(p) = path(app, kind)
        && let Ok(text) = std::fs::read_to_string(&p)
    {
        match serde_json::from_str(&text) {
            Ok(v) => items = v,
            Err(e) => log::warn!("{} is invalid, starting empty: {e}", kind.file()),
        }
    }
    items.truncate(kind.limit());
    Store {
        items: Mutex::new(items),
        io: Mutex::new(()),
    }
}

/// Loads both files into a fresh state. A missing or corrupt file gives an empty list.
pub fn load(app: &AppHandle) -> HistoryState {
    HistoryState {
        dictated: load_one(app, Kind::Dictated),
        copied: load_one(app, Kind::Copied),
    }
}

/// None until setup has loaded the files: the settings window can ask for history before that
/// (it did on Windows with a long history, and `state()` panicked, so dictt never started).
fn state(app: &AppHandle) -> Option<tauri::State<'_, HistoryState>> {
    let st = app.try_state::<HistoryState>();
    if st.is_none() {
        log::warn!("history asked for before it was loaded");
    }
    st
}

fn lock(s: &Store) -> std::sync::MutexGuard<'_, Vec<Entry>> {
    s.items.lock().unwrap_or_else(|e| e.into_inner())
}

/// Writes the current list on a background thread.
fn persist(app: &AppHandle, kind: Kind) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(p) = path(&app, kind) else { return };
        let Some(st) = state(&app) else { return };
        let s = st.get(kind);
        let _io = s.io.lock().unwrap_or_else(|e| e.into_inner());
        let json = match serde_json::to_string(&*lock(s)) {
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

pub fn list(app: &AppHandle, kind: Kind) -> Vec<Entry> {
    state(app).map(|st| lock(st.get(kind)).clone()).unwrap_or_default()
}

pub fn add(app: &AppHandle, kind: Kind, text: &str) -> Entry {
    let Some(st) = state(app) else {
        return Entry { id: now_ms(), at: now_ms(), text: text.to_string() };
    };
    let entry = {
        let mut items = lock(st.get(kind));
        if kind == Kind::Copied {
            // copied the same text again: move it to the top instead of a duplicate
            items.retain(|e| e.text != text);
        }
        let at = now_ms();
        let id = items.first().map_or(at, |e| at.max(e.id + 1));
        let entry = Entry {
            id,
            at,
            text: text.to_string(),
        };
        items.insert(0, entry.clone());
        items.truncate(kind.limit());
        entry
    };
    persist(app, kind);
    entry
}

pub fn delete(app: &AppHandle, kind: Kind, id: u64) {
    let Some(st) = state(app) else { return };
    lock(st.get(kind)).retain(|e| e.id != id);
    persist(app, kind);
}

pub fn clear(app: &AppHandle, kind: Kind) {
    let Some(st) = state(app) else { return };
    lock(st.get(kind)).clear();
    persist(app, kind);
}
