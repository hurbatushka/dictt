//! Usage stats for «О приложении»: words dictated and speaking time, totals and per day.
//! Only counts, never text. Kept in stats.json next to the history.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/// Days kept for «за неделю» and «за месяц».
const DAYS_KEPT: usize = 60;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Stats {
    pub words: u64,
    pub dictations: u64,
    pub speaking_ms: u64,
    /// first dictation, YYYY-MM-DD
    pub since: String,
    /// words per day, YYYY-MM-DD
    pub days: BTreeMap<String, u64>,
}

static STATS: Mutex<Option<Stats>> = Mutex::new(None);

fn path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("stats.json"))
}

fn with<T>(app: &AppHandle, f: impl FnOnce(&mut Stats) -> T) -> T {
    let mut g = STATS.lock().unwrap_or_else(|e| e.into_inner());
    let s = g.get_or_insert_with(|| {
        path(app)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    });
    f(s)
}

pub fn count_words(text: &str) -> u64 {
    text.split_whitespace()
        .filter(|w| w.chars().any(char::is_alphanumeric))
        .count() as u64
}

fn add(s: &mut Stats, day: &str, words: u64, spoke: Duration) {
    s.words += words;
    s.dictations += 1;
    s.speaking_ms += spoke.as_millis() as u64;
    if s.since.is_empty() {
        s.since = day.to_string();
    }
    *s.days.entry(day.to_string()).or_default() += words;
    while s.days.len() > DAYS_KEPT {
        let first = s.days.keys().next().cloned().unwrap_or_default();
        s.days.remove(&first);
    }
}

/// Counts one inserted dictation.
pub fn record(app: &AppHandle, text: &str, spoke: Duration) {
    let day = chrono::Local::now().format("%Y-%m-%d").to_string();
    let snapshot = with(app, |s| {
        add(s, &day, count_words(text), spoke);
        s.clone()
    });
    let Some(p) = path(app) else { return };
    std::thread::spawn(move || {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let tmp = p.with_extension("json.tmp");
        if let Ok(json) = serde_json::to_string(&snapshot)
            && std::fs::write(&tmp, json)
                .and_then(|_| std::fs::rename(&tmp, &p))
                .is_err()
        {
            log::warn!("stats write failed");
        }
    });
}

pub fn get(app: &AppHandle) -> Stats {
    with(app, |s| s.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_not_punctuation() {
        assert_eq!(count_words("Привет, мир — это тест 2.0 !"), 5);
    }

    #[test]
    fn keeps_totals_and_recent_days() {
        let mut s = Stats::default();
        for d in 0..70 {
            add(
                &mut s,
                &format!("2026-{:02}-{:02}", 1 + d / 28, 1 + d % 28),
                10,
                Duration::from_secs(3),
            );
        }
        assert_eq!(s.words, 700);
        assert_eq!(s.dictations, 70);
        assert_eq!(s.speaking_ms, 210_000);
        assert_eq!(s.since, "2026-01-01");
        assert_eq!(s.days.len(), DAYS_KEPT);
    }
}
