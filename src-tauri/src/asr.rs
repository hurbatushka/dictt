//! tinyasr models (one active at a time, switched by the speech language) and a per-dictation session worker.
use serde::Serialize;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::JoinHandle;
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Emitter, Manager};
use tinyasr::{Event, Models, Word};

/// Models tinyasr ships: file name, languages, download size (MB).
/// en-ru-uk comes with the app; the rest are downloaded on demand.
pub const CATALOG: &[(&str, &[&str], f64)] = &[
    ("en-ru-uk", &["ru", "uk", "en"], 31.9),
    ("en-es-it-pt", &["es", "it", "pt", "en"], 30.7),
    ("en-fa", &["fa", "en"], 28.7),
    ("en-km", &["km", "en"], 28.7),
    ("uz", &["uz", "en"], 32.6),
];
pub const DEFAULT_MODEL: &str = "en-ru-uk";
/// Model assets are pinned separately from the runtime; newer runtimes support these files.
const MODELS_URL: &str = "https://raw.githubusercontent.com/dkaraush/tinyasr/58079749c5b6b7a42b5fba3a7d14f9e65af2baa1/models";

struct Active {
    name: String,
    models: Arc<Models>,
    mb: f64,
}

static ACTIVE: RwLock<Option<Active>> = RwLock::new(None);
/// Serialises loads and downloads: two at once would only waste memory and bandwidth.
static BUSY: Mutex<()> = Mutex::new(());

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub name: String,
    pub langs: Vec<String>,
    pub size_mb: f64,
    pub loaded: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeechModel {
    pub name: String,
    pub langs: Vec<String>,
    pub size_mb: f64,
    pub downloaded: bool,
    pub active: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Progress {
    name: String,
    done: u64,
    total: u64,
}

pub fn loaded() -> bool {
    ACTIVE.read().map(|a| a.is_some()).unwrap_or(false)
}

/// Dictation in this language can start: GigaAM serves it, or tinyasr is loaded.
pub fn ready(lang: &str) -> bool {
    crate::gigaam::serves(lang) || loaded()
}

fn active_name() -> Option<String> {
    ACTIVE.read().ok()?.as_ref().map(|a| a.name.clone())
}

pub fn model_info() -> ModelInfo {
    let a = ACTIVE.read().ok();
    let a = a.as_ref().and_then(|a| a.as_ref());
    ModelInfo {
        name: a
            .map(|a| a.name.clone())
            .unwrap_or_else(|| DEFAULT_MODEL.into()),
        langs: a
            .map(|a| a.models.langs().iter().map(|s| s.to_string()).collect())
            .unwrap_or_default(),
        size_mb: a.map(|a| a.mb).unwrap_or(0.0),
        loaded: a.is_some(),
    }
}

/// The model to use for a language. "auto" and English keep the current model when it can.
pub fn model_for(lang: &str) -> &'static str {
    let current = active_name();
    let has = |name: &str, l: &str| {
        CATALOG
            .iter()
            .any(|(n, ls, _)| *n == name && ls.contains(&l))
    };
    if let Some(cur) = current.as_deref()
        && (lang == "auto" || has(cur, lang))
        && let Some((n, _, _)) = CATALOG.iter().find(|(n, _, _)| *n == cur)
    {
        return n;
    }
    CATALOG
        .iter()
        .find(|(_, ls, _)| ls.contains(&lang))
        .map(|(n, _, _)| *n)
        .unwrap_or(DEFAULT_MODEL)
}

fn resource(app: &AppHandle, file: &str) -> PathBuf {
    let p = app
        .path()
        .resolve(format!("models/{file}"), BaseDirectory::Resource)
        .unwrap_or_default();
    if p.exists() {
        return p;
    }
    // dev fallback: resources are not copied next to the binary
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../models")
        .join(file)
}

fn downloads(app: &AppHandle) -> PathBuf {
    app.path().app_data_dir().unwrap_or_default().join("models")
}

fn model_path(app: &AppHandle, name: &str) -> PathBuf {
    let bundled = resource(app, &format!("{name}.tzf"));
    if bundled.exists() {
        return bundled;
    }
    downloads(app).join(format!("{name}.tzf"))
}

pub fn list(app: &AppHandle) -> Vec<SpeechModel> {
    let active = active_name();
    CATALOG
        .iter()
        .map(|(n, ls, mb)| SpeechModel {
            name: n.to_string(),
            langs: ls.iter().map(|s| s.to_string()).collect(),
            size_mb: *mb,
            downloaded: model_path(app, n).exists(),
            active: active.as_deref() == Some(*n),
        })
        .collect()
}

fn load(app: &AppHandle, name: &str) -> Result<(), String> {
    if active_name().as_deref() == Some(name) {
        return Ok(());
    }
    let asr = model_path(app, name);
    let vad = resource(app, "silero_vad.onnx");
    let asr_bytes = std::fs::read(&asr).map_err(|e| format!("{}: {e}", asr.display()))?;
    let vad_bytes = std::fs::read(&vad).map_err(|e| format!("{}: {e}", vad.display()))?;
    let mb = (asr_bytes.len() as f64 / 1_048_576.0 * 10.0).round() / 10.0;
    let mut models = Models::load(tinyasr::Files {
        asr: &asr_bytes,
        vad: &vad_bytes,
    })
    .map_err(|e| e.to_string())?;
    models.set_threads(4);
    // a dictation already running keeps its own Arc to the old model
    *ACTIVE.write().map_err(|e| e.to_string())? = Some(Active {
        name: name.into(),
        models: Arc::new(models),
        mb,
    });
    log::info!("model {name} loaded");
    Ok(())
}

/// Counts compressed bytes read, for the download progress.
struct Counting<R, F: FnMut(u64)> {
    inner: R,
    done: u64,
    tick: F,
}

impl<R: Read, F: FnMut(u64)> Read for Counting<R, F> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.done += n as u64;
        (self.tick)(self.done);
        Ok(n)
    }
}

fn download(app: &AppHandle, name: &str) -> Result<(), String> {
    let dir = downloads(app);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let url = format!("{MODELS_URL}/{name}.tzf.gz");
    log::info!("downloading model {name}");
    let resp = ureq::get(&url)
        .call()
        .map_err(|e| format!("не удалось скачать модель: {e}"))?;
    let total = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0);
    let mut last = 0u64;
    let reader = Counting {
        inner: resp.into_body().into_reader(),
        done: 0,
        tick: |done: u64| {
            // не чаще чем раз на 256 КБ
            if done - last >= 256 * 1024 || done == total {
                last = done;
                let _ = app.emit(
                    "models://progress",
                    Progress {
                        name: name.into(),
                        done,
                        total,
                    },
                );
            }
        },
    };
    let tmp = dir.join(format!("{name}.tzf.part"));
    let mut out = std::fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut gz = flate2::read::GzDecoder::new(reader);
    std::io::copy(&mut gz, &mut out).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("загрузка прервалась: {e}")
    })?;
    drop(out);
    std::fs::rename(&tmp, dir.join(format!("{name}.tzf"))).map_err(|e| e.to_string())?;
    log::info!("model {name} downloaded");
    Ok(())
}

/// Makes the language usable: downloads its model if needed and makes it the active one.
pub fn prepare(app: &AppHandle, lang: &str) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    let name = model_for(lang);
    if !model_path(app, name).exists() {
        download(app, name)?;
    }
    load(app, name)
}

/// Loads the model for the saved language at startup (the bundled one if that model is not downloaded).
pub fn load_async(app: &AppHandle, lang: String) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("dictt-models".into())
        .spawn(move || {
            crate::gigaam::load_saved(&app);
            let _busy = BUSY.lock();
            let name = model_for(&lang);
            let name = if model_path(&app, name).exists() {
                name
            } else {
                DEFAULT_MODEL
            };
            if let Err(e) = load(&app, name) {
                log::error!("failed to load models: {e}");
            }
        });
}

/// A model language code ("uz-Latn") belongs to a language ("uz").
fn is_lang(code: &str, lang: &str) -> bool {
    code == lang
        || code
            .strip_prefix(lang)
            .is_some_and(|r| r.starts_with(['-', '_']))
}

enum Msg {
    Audio(Vec<f32>),
    Finish(std::time::Instant),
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

/// GigaAM: collects the recording and recognizes it at once when the key stops it.
fn run_whole(rx: mpsc::Receiver<Msg>) -> String {
    let mut pcm: Vec<f32> = Vec::new();
    while let Ok(msg) = rx.recv() {
        match msg {
            Msg::Audio(chunk) => pcm.extend_from_slice(&chunk),
            Msg::Finish(requested_at) => {
                let text = crate::gigaam::recognize(&pcm);
                log::info!(
                    "asr finish took {} ms (whole recording)",
                    requested_at.elapsed().as_millis()
                );
                return text;
            }
            Msg::Cancel => return String::new(),
        }
    }
    String::new()
}

fn run(
    models: &Models,
    langs: Vec<String>,
    rx: mpsc::Receiver<Msg>,
    on_partial: impl Fn(String),
) -> String {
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
            Msg::Finish(requested_at) => {
                let queued_ms = requested_at.elapsed().as_millis();
                let t = std::time::Instant::now();
                handle(session.push(&pad), &mut committed);
                let ev = session.finish();
                handle(ev, &mut committed);
                log::info!(
                    "asr finish took {} ms (audio queue drain: {queued_ms} ms, total stop latency: {} ms)",
                    t.elapsed().as_millis(),
                    requested_at.elapsed().as_millis()
                );
                break;
            }
            Msg::Cancel => return String::new(),
        }
    }
    committed
}

impl AsrSession {
    pub fn start(lang: &str, on_partial: impl Fn(String) + Send + 'static) -> Option<AsrSession> {
        if crate::gigaam::serves(lang) {
            // the whole recording is recognized after stop: there are no partial words to show
            drop(on_partial);
            let (tx, rx) = mpsc::channel();
            let handle = std::thread::Builder::new()
                .name("dictt-asr".into())
                .spawn(move || run_whole(rx))
                .ok()?;
            return Some(AsrSession { tx, handle });
        }
        let models = ACTIVE.read().ok()?.as_ref()?.models.clone();
        let all: Vec<String> = models.langs().iter().map(|s| s.to_string()).collect();
        // uz has several writing variants ("uz-Latn", "uz-Cyrl"...): a language matches all its variants
        let picked: Vec<String> = all.iter().filter(|l| is_lang(l, lang)).cloned().collect();
        let langs = if lang == "auto" || picked.is_empty() {
            all
        } else {
            picked
        };
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("dictt-asr".into())
            .spawn(move || run(&models, langs, rx, on_partial))
            .ok()?;
        Some(AsrSession { tx, handle })
    }

    pub fn sink(&self) -> AudioSink {
        AudioSink(self.tx.clone())
    }

    pub fn finish(self) -> String {
        let _ = self.tx.send(Msg::Finish(std::time::Instant::now()));
        self.handle.join().unwrap_or_default()
    }

    pub fn cancel(self) {
        let _ = self.tx.send(Msg::Cancel);
        let _ = self.handle.join();
    }
}

/// Whether a model is on the computer (bundled or downloaded).
pub fn downloaded(app: &AppHandle, name: &str) -> bool {
    model_path(app, name).exists()
}

/// Downloads a model if needed, without making it the dictation model.
pub fn ensure(app: &AppHandle, name: &str) -> Result<(), String> {
    let _busy = BUSY.lock().map_err(|e| e.to_string())?;
    if !model_path(app, name).exists() {
        download(app, name)?;
    }
    Ok(())
}

/// A model for a recognizer of its own (subtitles) and all its languages: the dictation model
/// when it is the same one, otherwise loaded separately.
pub fn load_extra(app: &AppHandle, name: &str) -> Result<(Arc<Models>, Vec<String>), String> {
    let active = ACTIVE
        .read()
        .ok()
        .and_then(|a| a.as_ref().filter(|a| a.name == name).map(|a| a.models.clone()));
    let models = match active {
        Some(m) => m,
        None => {
            let asr = model_path(app, name);
            let vad = resource(app, "silero_vad.onnx");
            let asr_bytes = std::fs::read(&asr).map_err(|e| format!("{}: {e}", asr.display()))?;
            let vad_bytes = std::fs::read(&vad).map_err(|e| format!("{}: {e}", vad.display()))?;
            let mut m = Models::load(tinyasr::Files {
                asr: &asr_bytes,
                vad: &vad_bytes,
            })
            .map_err(|e| e.to_string())?;
            m.set_threads(2);
            Arc::new(m)
        }
    };
    let langs = models.langs().iter().map(|s| s.to_string()).collect();
    Ok((models, langs))
}

/// A long recognition for a meeting: every finished sentence is reported with its time.
pub struct Segment {
    /// seconds from the start of this stream
    pub start: f32,
    pub end: f32,
    pub text: String,
}

pub struct SegmentStream {
    tx: Sender<Msg>,
    handle: JoinHandle<String>,
}

impl SegmentStream {
    pub fn start(
        lang: &str,
        on_segment: impl Fn(Segment) + Send + 'static,
    ) -> Option<SegmentStream> {
        let models = ACTIVE.read().ok()?.as_ref()?.models.clone();
        let all: Vec<String> = models.langs().iter().map(|s| s.to_string()).collect();
        let picked: Vec<String> = all.iter().filter(|l| is_lang(l, lang)).cloned().collect();
        let langs = if lang == "auto" || picked.is_empty() {
            all
        } else {
            picked
        };
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("dictt-meeting-asr".into())
            .spawn(move || run_segments(&models, langs, rx, on_segment))
            .ok()?;
        Some(SegmentStream { tx, handle })
    }

    pub fn sink(&self) -> AudioSink {
        AudioSink(self.tx.clone())
    }

    /// Flushes the last sentence and waits for it.
    pub fn finish(self) {
        let _ = self.tx.send(Msg::Finish(std::time::Instant::now()));
        let _ = self.handle.join();
    }
}

fn run_segments(
    models: &Models,
    langs: Vec<String>,
    rx: mpsc::Receiver<Msg>,
    on_segment: impl Fn(Segment),
) -> String {
    let refs: Vec<&str> = langs.iter().map(|s| s.as_str()).collect();
    let mut session = tinyasr::Session::new(models, &refs, tinyasr::Options::default());
    let pad = vec![0.0f32; tinyasr::SAMPLE_RATE as usize * 3 / 10];
    let shift = pad.len() as f32 / tinyasr::SAMPLE_RATE as f32;
    let emit = |events: Vec<Event>| {
        for e in events {
            if let Event::Commit(words) = e
                && let (Some(first), Some(last)) = (words.first(), words.last())
            {
                let mut text = String::new();
                join_words(&words, &mut text);
                let text = text.trim().to_string();
                if !text.is_empty() {
                    on_segment(Segment {
                        start: (first.start - shift).max(0.0),
                        end: (last.end - shift).max(0.0),
                        text,
                    });
                }
            }
        }
    };
    emit(session.push(&pad));
    while let Ok(msg) = rx.recv() {
        match msg {
            Msg::Audio(chunk) => emit(session.push(&chunk)),
            Msg::Finish(_) => {
                emit(session.push(&pad));
                emit(session.finish());
                break;
            }
            Msg::Cancel => break,
        }
    }
    String::new()
}

#[cfg(test)]
pub(crate) fn load_files(asr: &Path, vad: &Path) -> Result<(), String> {
    let asr_bytes = std::fs::read(asr).map_err(|e| e.to_string())?;
    let vad_bytes = std::fs::read(vad).map_err(|e| e.to_string())?;
    let mut models = Models::load(tinyasr::Files {
        asr: &asr_bytes,
        vad: &vad_bytes,
    })
    .map_err(|e| e.to_string())?;
    models.set_threads(4);
    *ACTIVE.write().map_err(|e| e.to_string())? = Some(Active {
        name: DEFAULT_MODEL.into(),
        models: Arc::new(models),
        mb: 0.0,
    });
    Ok(())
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
        let path = std::env::var("DICTT_SPEECH").unwrap_or_else(|_| {
            format!("{}/tests/fixtures/privet.f32", env!("CARGO_MANIFEST_DIR"))
        });
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
        load_files(&root.join("en-ru-uk.tzf"), &root.join("silero_vad.onnx")).expect("models load");
        let bytes = std::fs::read(path).expect("audio");
        let audio: Vec<f32> = bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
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
            assert!(
                low.contains("привет") && low.contains("провер"),
                "unexpected transcript: {text}"
            );
        }
    }

    /// Checks a downloadable model: `DICTT_MODEL_GZ=/path/en-es-it-pt.tzf.gz cargo test gz_model -- --ignored`.
    #[test]
    #[ignore = "needs a .tzf.gz model file"]
    fn gz_model_unpacks_and_loads() {
        let Ok(path) = std::env::var("DICTT_MODEL_GZ") else {
            return;
        };
        let mut bytes = Vec::new();
        flate2::read::GzDecoder::new(std::fs::File::open(&path).unwrap())
            .read_to_end(&mut bytes)
            .unwrap();
        let vad =
            std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../models/silero_vad.onnx"))
                .unwrap();
        let models = Models::load(tinyasr::Files {
            asr: &bytes,
            vad: &vad,
        })
        .expect("model loads");
        let name = Path::new(&path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .replace(".tzf.gz", "");
        let (_, langs, _) = CATALOG
            .iter()
            .find(|(n, _, _)| *n == name)
            .expect("in catalog");
        let have = models.langs();
        println!("{name}: {have:?}");
        for l in *langs {
            assert!(
                have.iter().any(|h| is_lang(h, l)),
                "{l} missing in {have:?}"
            );
        }
    }
}
