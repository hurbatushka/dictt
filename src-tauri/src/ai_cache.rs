//! The AI answers dictt has already got: the same text, mode prompt, service and model give the
//! saved answer at once, without a request. Kept in ai-cache.json next to the history.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

const MAX: usize = 2000;
const TTL_MS: u64 = 30 * 24 * 3600 * 1000;

#[derive(Serialize, Deserialize, Clone)]
struct Hit {
    at: u64,
    out: String,
}

static FILE: OnceLock<PathBuf> = OnceLock::new();
static MEM: Mutex<Option<HashMap<String, Hit>>> = Mutex::new(None);
/// serialises writes of the file
static IO: Mutex<()> = Mutex::new(());

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn init(app: &AppHandle) {
    if let Ok(dir) = app.path().app_data_dir() {
        let _ = FILE.set(dir.join("ai-cache.json"));
    }
}

fn with<T>(f: impl FnOnce(&mut HashMap<String, Hit>) -> T) -> T {
    let mut g = MEM.lock().unwrap_or_else(|e| e.into_inner());
    let map = g.get_or_insert_with(|| {
        FILE.get()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    });
    f(map)
}

fn save(map: &HashMap<String, Hit>) {
    let Some(p) = FILE.get().cloned() else { return };
    let Ok(json) = serde_json::to_string(map) else {
        return;
    };
    std::thread::spawn(move || {
        let _io = IO.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, json)
            .and_then(|_| std::fs::rename(&tmp, &p))
            .is_err()
        {
            log::warn!("ai cache: write failed");
        }
    });
}

/// A key from everything that decides the answer; only its hash is kept.
pub fn key(parts: &[&str]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update((p.len() as u64).to_le_bytes());
        h.update(p.as_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub fn get(key: &str) -> Option<String> {
    with(|m| {
        let hit = m.get(key)?;
        (now().saturating_sub(hit.at) < TTL_MS).then(|| hit.out.clone())
    })
}

pub fn put(key: String, out: &str) {
    with(|m| {
        let t = now();
        m.retain(|_, h| t.saturating_sub(h.at) < TTL_MS);
        m.insert(
            key,
            Hit {
                at: t,
                out: out.to_string(),
            },
        );
        if m.len() > MAX {
            let mut ages: Vec<u64> = m.values().map(|h| h.at).collect();
            ages.sort_unstable();
            let cut = ages[m.len() - MAX];
            m.retain(|_, h| h.at >= cut);
        }
        save(m);
    });
}

pub fn count() -> usize {
    with(|m| m.len())
}

pub fn clear() {
    with(|m| {
        m.clear();
        save(m);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_differ_by_every_part_and_keep_the_order() {
        assert_eq!(key(&["a", "b"]), key(&["a", "b"]));
        assert_ne!(key(&["a", "b"]), key(&["b", "a"]));
        // lengths are part of the key: "ab"+"c" is not "a"+"bc"
        assert_ne!(key(&["ab", "c"]), key(&["a", "bc"]));
    }

    #[test]
    fn remembers_and_forgets() {
        let k = key(&["test", "remembers_and_forgets"]);
        assert_eq!(get(&k), None);
        put(k.clone(), "ответ");
        assert_eq!(get(&k).as_deref(), Some("ответ"));
        clear();
        assert_eq!(get(&k), None);
    }
}
