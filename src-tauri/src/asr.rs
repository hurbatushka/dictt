//! tinyasr models (loaded once in the background) and a per-dictation session worker.
use serde::Serialize;
use std::path::Path;
use std::sync::mpsc::{self, Sender};
use std::sync::OnceLock;
use std::thread::JoinHandle;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager};
use tinyasr::{Event, Models, Word};

static MODELS: OnceLock<Models> = OnceLock::new();
static MODEL_MB: OnceLock<f64> = OnceLock::new();

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub name: String,
    pub langs: Vec<String>,
    pub size_mb: f64,
    pub loaded: bool,
}

pub fn loaded() -> bool {
    MODELS.get().is_some()
}

pub fn model_info() -> ModelInfo {
    ModelInfo {
        name: "en-ru-uk".into(),
        langs: MODELS.get().map(|m| m.langs().iter().map(|s| s.to_string()).collect()).unwrap_or_default(),
        size_mb: MODEL_MB.get().copied().unwrap_or(0.0),
        loaded: loaded(),
    }
}

fn load_files(asr: &Path, vad: &Path) -> Result<(), String> {
    let asr_bytes = std::fs::read(asr).map_err(|e| format!("{}: {e}", asr.display()))?;
    let vad_bytes = std::fs::read(vad).map_err(|e| format!("{}: {e}", vad.display()))?;
    let _ = MODEL_MB.set((asr_bytes.len() as f64 / 1_048_576.0 * 10.0).round() / 10.0);
    let mut models = Models::load(tinyasr::Files { asr: &asr_bytes, vad: &vad_bytes }).map_err(|e| e.to_string())?;
    models.set_threads(4);
    let _ = MODELS.set(models);
    Ok(())
}

pub fn load_async(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new().name("dictt-models".into()).spawn(move || {
        let resolve = |n: &str| app.path().resolve(format!("models/{n}"), BaseDirectory::Resource);
        let (Ok(asr), Ok(vad)) = (resolve("en-ru-uk.tzf"), resolve("silero_vad.onnx")) else {
            log::error!("model resources not found");
            return;
        };
        // dev fallback: resources are not copied next to the binary
        let (asr, vad) = if asr.exists() && vad.exists() {
            (asr, vad)
        } else {
            let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
            (root.join("en-ru-uk.tzf"), root.join("silero_vad.onnx"))
        };
        match load_files(&asr, &vad) {
            Ok(()) => log::info!("models loaded"),
            Err(e) => log::error!("failed to load models: {e}"),
        }
    });
}

enum Msg {
    Audio(Vec<f32>),
    Finish,
    Cancel,
}

pub struct AsrSession {
    tx: Sender<Msg>,
    handle: JoinHandle<String>,
}

#[derive(Clone)]
pub struct AudioSink(Sender<Msg>);

impl AudioSink {
    pub fn push(&self, chunk: Vec<f32>) {
        let _ = self.0.send(Msg::Audio(chunk));
    }
}

pub fn join_words(words: &[Word], out: &mut String) {
    for w in words {
        if !out.is_empty() && !w.join {
            out.push(' ');
        }
        out.push_str(&w.text);
    }
}

fn run(models: &'static Models, langs: Vec<String>, rx: mpsc::Receiver<Msg>, on_partial: impl Fn(String)) -> String {
    let refs: Vec<&str> = langs.iter().map(|s| s.as_str()).collect();
    let mut session = tinyasr::Session::new(models, &refs, tinyasr::Options::default());
    let mut committed = String::new();
    let handle = |events: Vec<Event>, committed: &mut String| {
        for e in events {
            match e {
                Event::Commit(words) => join_words(&words, committed),
                Event::Partial { open, tail } => {
                    let mut text = committed.clone();
                    join_words(&open, &mut text);
                    join_words(&tail, &mut text);
                    on_partial(text);
                }
                _ => {}
            }
        }
    };
    // tinyasr's VAD needs a little silence around speech, otherwise the first/last word is lost
    let pad = vec![0.0f32; tinyasr::SAMPLE_RATE as usize * 3 / 10];
    handle(session.push(&pad), &mut committed);
    while let Ok(msg) = rx.recv() {
        match msg {
            Msg::Audio(chunk) => {
                let ev = session.push(&chunk);
                handle(ev, &mut committed);
            }
            Msg::Finish => {
                let t = std::time::Instant::now();
                handle(session.push(&pad), &mut committed);
                let ev = session.finish();
                handle(ev, &mut committed);
                log::info!("asr finish took {} ms", t.elapsed().as_millis());
                break;
            }
            Msg::Cancel => return String::new(),
        }
    }
    committed
}

impl AsrSession {
    pub fn start(lang: &str, on_partial: impl Fn(String) + Send + 'static) -> Option<AsrSession> {
        let models = MODELS.get()?;
        let langs: Vec<String> = if lang == "auto" {
            vec!["ru".into(), "uk".into(), "en".into()]
        } else {
            vec![lang.to_string()]
        };
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("dictt-asr".into())
            .spawn(move || run(models, langs, rx, on_partial))
            .ok()?;
        Some(AsrSession { tx, handle })
    }

    pub fn sink(&self) -> AudioSink {
        AudioSink(self.tx.clone())
    }

    pub fn finish(self) -> String {
        let _ = self.tx.send(Msg::Finish);
        self.handle.join().unwrap_or_default()
    }

    pub fn cancel(self) {
        let _ = self.tx.send(Msg::Cancel);
        let _ = self.handle.join();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "loads the 30+ MB model"]
    fn silence_session_does_not_panic() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
        load_files(&root.join("en-ru-uk.tzf"), &root.join("silero_vad.onnx")).expect("models load");
        assert!(loaded());
        let s = AsrSession::start("ru", |_| {}).expect("session");
        let sink = s.sink();
        for _ in 0..50 {
            sink.push(vec![0.0; 320]);
        }
        assert!(s.finish().trim().is_empty());
    }
}

#[cfg(test)]
mod speech_test {
    use super::*;

    /// Needs the models (scripts/fetch-models.sh): cargo test -- --include-ignored speech
    /// DICTT_SPEECH=/path/to/f32le-16k.raw overrides the bundled phrase.
    #[test]
    #[ignore = "needs the models"]
    fn speech_file_transcribes() {
        let path = std::env::var("DICTT_SPEECH")
            .unwrap_or_else(|_| format!("{}/tests/fixtures/privet.f32", env!("CARGO_MANIFEST_DIR")));
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
        load_files(&root.join("en-ru-uk.tzf"), &root.join("silero_vad.onnx")).expect("models load");
        let bytes = std::fs::read(path).expect("audio");
        let audio: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
        let s = AsrSession::start("ru", |_| {}).expect("session");
        let sink = s.sink();
        for c in audio.chunks(320) {
            sink.push(c.to_vec());
        }
        let text = s.finish();
        println!("TRANSCRIPT: {text}");
        assert!(!text.trim().is_empty());
        if std::env::var("DICTT_SPEECH").is_err() {
            // the bundled phrase: "Привет, это проверка диктовки."
            let low = text.to_lowercase();
            assert!(low.contains("привет") && low.contains("провер"), "unexpected transcript: {text}");
        }
    }
}
