//! GigaAM recognizers (through transcribe.cpp) that dictation can use instead of tinyasr.
//! They recognize the whole recording once the key stops it, so there is no live text, and know
//! Russian and English only: other speech languages stay on tinyasr. Meetings and subtitles always
//! use tinyasr, which streams.
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Mutex, RwLock};
use tauri::{AppHandle, Emitter, Manager};
use transcribe_cpp::{Model, RunOptions, Session};

pub struct Recognizer {
    pub id: &'static str,
    pub title: &'static str,
    pub note: &'static str,
    pub size_mb: f64,
    /// pinned to a repository revision, so the checksum stays valid
    url: &'static str,
    sha256: &'static str,
}

pub const CATALOG: &[Recognizer] = &[
    Recognizer {
        id: "gigaam-v4",
        title: "GigaAM-v4",
        note: "Модель Сбера, точнее tinyasr на русской речи",
        size_mb: 243.3,
        url: "https://huggingface.co/handy-computer/gigaam-v4-e2e-rnnt-gguf/resolve/442d9ac7b0e71f6db48ad8021600a51bf48509c8/gigaam-v4-e2e-rnnt-Q8_0.gguf",
        sha256: "debd6179b9948beba5c60c0944285e577f732610dd50dee1233884e4b46e3e29",
    },
    Recognizer {
        id: "gigaam-dev",
        title: "GigaAM-Dev",
        note: "GigaAM-v4, дообученная на IT-терминах: Claude Code, GitHub, vLLM",
        size_mb: 243.3,
        url: "https://huggingface.co/alesha-pro/GigaAM-Dev-GGUF/resolve/102584fc3d286fb9bbfdffdec223141fe8000a2f/GigaAM-Dev-Q8_0.gguf",
        sha256: "058bf20a7e3ad2184b25178aa4ec00fcaf6f7622d4563641521d0e98f6b7448b",
    },
];

/// Speech languages GigaAM recognizes ("auto" means one of these too).
pub const LANGS: &[&str] = &["ru", "en"];

struct Loaded {
    id: String,
    session: Mutex<Session>,
}

static LOADED: RwLock<Option<Loaded>> = RwLock::new(None);
/// Serialises downloads and loads: two at once would only waste memory and bandwidth.
static BUSY: Mutex<()> = Mutex::new(());

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecognizerInfo {
    pub id: String,
    pub title: String,
    pub note: String,
    pub size_mb: f64,
    pub downloaded: bool,
    /// loaded and recognizing dictation now
    pub active: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    name: String,
    done: u64,
    total: u64,
}

fn find(id: &str) -> Option<&'static Recognizer> {
    CATALOG.iter().find(|r| r.id == id)
}

fn path(app: &AppHandle, id: &str) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_default()
        .join("models")
        .join(format!("{id}.gguf"))
}

pub fn downloaded(app: &AppHandle, id: &str) -> bool {
    path(app, id).exists()
}

fn loaded_id() -> Option<String> {
    LOADED.read().ok()?.as_ref().map(|l| l.id.clone())
}

pub fn list(app: &AppHandle) -> Vec<RecognizerInfo> {
    let active = loaded_id();
    CATALOG
        .iter()
        .map(|r| RecognizerInfo {
            id: r.id.into(),
            title: r.title.into(),
            note: r.note.into(),
            size_mb: r.size_mb,
            downloaded: downloaded(app, r.id),
            active: active.as_deref() == Some(r.id),
        })
        .collect()
}

/// A speech language GigaAM knows ("auto" means one of them).
fn knows(lang: &str) -> bool {
    lang == "auto" || LANGS.contains(&lang)
}

/// Whether GigaAM recognizes dictation in this speech language: a model is chosen and loaded.
pub fn serves(lang: &str) -> bool {
    knows(lang) && LOADED.read().map(|l| l.is_some()).unwrap_or(false)
}

fn download(app: &AppHandle, r: &Recognizer) -> Result<(), String> {
    let file = path(app, r.id);
    let dir = file.parent().unwrap_or(&file).to_path_buf();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    log::info!("downloading recognizer {}", r.id);
    let resp = ureq::get(r.url)
        .call()
        .map_err(|e| format!("не удалось скачать модель: {e}"))?;
    let total = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let tmp = dir.join(format!("{}.gguf.part", r.id));
    let result = (|| -> Result<(), String> {
        let mut body = resp.into_body().into_reader();
        let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
        let mut hash = Sha256::new();
        let mut buf = vec![0u8; 256 * 1024];
        let (mut done, mut last) = (0u64, 0u64);
        loop {
            let n = body
                .read(&mut buf)
                .map_err(|e| format!("загрузка прервалась: {e}"))?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
            out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            done += n as u64;
            // no more often than every 256 KB, like the tinyasr downloads
            if done - last >= 256 * 1024 || done == total {
                last = done;
                let _ = app.emit(
                    "models://progress",
                    Progress {
                        name: r.id.into(),
                        done,
                        total,
                    },
                );
            }
        }
        let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        if got != r.sha256 {
            return Err("модель скачалась с ошибкой, попробуйте ещё раз".into());
        }
        Ok(())
    })();
    if let Err(e) = result {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    std::fs::rename(&tmp, &file).map_err(|e| e.to_string())?;
    log::info!("recognizer {} downloaded", r.id);
    Ok(())
}

fn load(app: &AppHandle, id: &str) -> Result<(), String> {
    if loaded_id().as_deref() == Some(id) {
        return Ok(());
    }
    let started = std::time::Instant::now();
    let session = Model::load(path(app, id))
        .and_then(|m| m.session())
        .map_err(|e| format!("не удалось загрузить модель: {e}"))?;
    // waits for a recognition in progress to finish with the old model
    *LOADED.write().map_err(|e| e.to_string())? = Some(Loaded {
        id: id.into(),
        session: Mutex::new(session),
    });
    log::info!(
        "recognizer {id} loaded in {} ms",
        started.elapsed().as_millis()
    );
    Ok(())
}

fn unload() {
    if let Ok(mut l) = LOADED.write()
        && l.take().is_some()
    {
        log::info!("recognizer unloaded, dictation uses tinyasr");
    }
}

/// Makes a recognizer the dictation one: downloads it if needed and loads it. An empty id
/// goes back to tinyasr and frees the memory.
pub fn prepare(app: &AppHandle, id: &str) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    if id.is_empty() {
        unload();
        return Ok(());
    }
    let r = find(id).ok_or_else(|| format!("неизвестная модель: {id}"))?;
    if !downloaded(app, id) {
        download(app, r)?;
    }
    load(app, id)
}

/// Deletes a downloaded recognizer that is not the chosen one.
pub fn remove(app: &AppHandle, id: &str) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    find(id).ok_or_else(|| format!("неизвестная модель: {id}"))?;
    if crate::settings::current(app).recognizer == id {
        return Err("Сначала выберите другую модель".into());
    }
    if loaded_id().as_deref() == Some(id) {
        unload();
    }
    let file = path(app, id);
    // a download cut short by quitting leaves its .part behind
    let _ = std::fs::remove_file(file.with_extension("gguf.part"));
    match std::fs::remove_file(file) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

/// Loads the saved recognizer at startup. A missing file leaves dictation on tinyasr.
pub fn load_saved(app: &AppHandle) {
    // under BUSY: a choice made meanwhile in the settings wins over the one read here
    let _busy = BUSY.lock();
    let id = crate::settings::current(app).recognizer;
    if id.is_empty() {
        return;
    }
    if find(&id).is_none() || !downloaded(app, &id) {
        log::warn!("recognizer {id} is not on this computer, dictation uses tinyasr");
        return;
    }
    if let Err(e) = load(app, &id) {
        log::error!("{e}");
    }
}

/// 16 kHz mono f32 -> text. Near-silence gives an empty string: on it the model invents words.
pub fn recognize(pcm: &[f32]) -> String {
    let peak = pcm.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    if pcm.len() < 16000 / 10 || peak < 0.004 {
        return String::new();
    }
    let Ok(loaded) = LOADED.read() else {
        return String::new();
    };
    let Some(loaded) = loaded.as_ref() else {
        return String::new();
    };
    let mut session = loaded.session.lock().unwrap_or_else(|e| e.into_inner());
    let started = std::time::Instant::now();
    match session.run(pcm, &RunOptions::default()) {
        Ok(t) => {
            log::info!(
                "{} recognized {:.1} s of audio in {} ms",
                loaded.id,
                pcm.len() as f32 / 16000.0,
                started.elapsed().as_millis()
            );
            t.text.trim().to_string()
        }
        // a cut-off or repeating output still carries the text recognized so far
        Err(e) => {
            log::error!("{} failed: {e}", loaded.id);
            e.partial()
                .map(|t| t.text.trim().to_string())
                .unwrap_or_default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_is_pinned_and_checksummed() {
        for r in CATALOG {
            assert_eq!(
                CATALOG.iter().filter(|x| x.id == r.id).count(),
                1,
                "{}",
                r.id
            );
            assert!(r.url.starts_with("https://"), "{}", r.id);
            assert!(
                !r.url.contains("/resolve/main/"),
                "{} must pin a revision",
                r.id
            );
            assert_eq!(r.sha256.len(), 64, "{}", r.id);
            assert!(
                r.sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            );
        }
    }

    #[test]
    fn silence_is_not_sent_to_the_model() {
        // no model is loaded here: a silent buffer must come back empty before any model call
        assert_eq!(recognize(&vec![0.0; 16000 * 3]), "");
        assert_eq!(recognize(&[0.5; 100]), "");
    }

    #[test]
    fn languages_outside_gigaam_stay_on_tinyasr() {
        assert!(knows("ru") && knows("en") && knows("auto"));
        assert!(!knows("uk") && !knows("es"));
    }

    /// Needs a GigaAM file: DICTT_GIGAAM=/path/model.gguf cargo test gigaam_speech -- --ignored
    /// Runs the session directly: the shared model slot would send other tests' dictation to GigaAM.
    #[test]
    #[ignore = "needs a GigaAM model file"]
    fn gigaam_speech_transcribes() {
        let Ok(model) = std::env::var("DICTT_GIGAAM") else {
            return;
        };
        let mut session = Model::load(&model).unwrap().session().unwrap();
        let bytes = std::fs::read(format!(
            "{}/tests/fixtures/privet.f32",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        let audio: Vec<f32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| f32::from_le_bytes(*b))
            .collect();
        let text = session
            .run(&audio, &RunOptions::default())
            .unwrap()
            .text
            .to_lowercase();
        println!("TRANSCRIPT: {text}");
        assert!(text.contains("привет") && text.contains("провер"), "{text}");
    }
}
