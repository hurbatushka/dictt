//! Live subtitles: speech (the computer's sound or the microphone) is recognized by tinyasr, which
//! detects the language among those of the chosen model, translated by local Marian models
//! (directly or through English) into the chosen language and shown at the bottom of the screen.
//! Nothing leaves the computer.
mod board;
mod catalog;
mod model;
mod spm;
mod translate;
mod window;

use crate::audio::Recorder;
use crate::system_audio::SystemAudio;
use board::{Board, Line, Translate};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    /// what the computer plays: a call, a video
    System,
    Microphone,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SubtitleSettings {
    pub source: Source,
    /// the tinyasr model whose languages are detected ("en-es-it-pt")
    pub group: String,
    /// the language subtitles are shown in ("ru")
    pub target: String,
    /// px, of the translated line
    pub font_size: u32,
    /// show what was said above the translation
    pub original: bool,
    /// global shortcut that turns subtitles on and off ("Alt+Shift+KeyS"); empty = none
    pub shortcut: String,
}

impl Default for SubtitleSettings {
    fn default() -> Self {
        Self {
            source: Source::System,
            group: "en-es-it-pt".into(),
            target: "ru".into(),
            font_size: 26,
            original: false,
            shortcut: "Alt+Shift+KeyS".into(),
        }
    }
}

/// Lines are cleared after this long without speech.
const QUIET: Duration = Duration::from_secs(7);
/// Silence fed to the recognizer when no sound comes (Windows loopback sends nothing while
/// nothing plays), so the last phrase still ends.
const IDLE_FEED: Duration = Duration::from_millis(300);

enum AsrMsg {
    Audio(Vec<f32>),
    Stop,
}

enum TextMsg {
    /// the speaker's language from now on
    Lang(String),
    Live(String),
    Commit(String),
    Stop,
}

enum Capture {
    System(#[allow(dead_code)] SystemAudio),
    Mic(#[allow(dead_code)] Recorder),
}

struct Running {
    source: Source,
    /// group and target it was started with
    langs: (String, String),
    capture: Option<Capture>,
    asr_tx: Sender<AsrMsg>,
    asr: Option<JoinHandle<()>>,
    worker: Option<JoinHandle<()>>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
/// The error of the last start, shown in settings.
static LAST_ERROR: Mutex<Option<String>> = Mutex::new(None);

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub running: bool,
    pub source: Option<Source>,
    /// every model the chosen languages need is on the computer
    pub model_ready: bool,
    /// MB still to download
    pub download_mb: u64,
    /// MB the translation models of the chosen languages take on disk
    pub disk_mb: u64,
    /// the language detected while running
    pub lang: Option<String>,
    pub error: Option<String>,
}

/// The tinyasr model to listen with: the chosen one if it exists.
fn group(s: &SubtitleSettings) -> &'static str {
    crate::asr::CATALOG
        .iter()
        .find(|(n, _, _)| *n == s.group)
        .map(|(n, _, _)| *n)
        .unwrap_or("en-es-it-pt")
}

fn group_langs(s: &SubtitleSettings) -> Vec<String> {
    crate::asr::CATALOG
        .iter()
        .find(|(n, _, _)| *n == group(s))
        .map(|(_, ls, _)| ls.iter().map(|l| l.to_string()).collect())
        .unwrap_or_default()
}

fn needed(s: &SubtitleSettings) -> Vec<&'static catalog::Model> {
    catalog::needed(&group_langs(s), &s.target)
}

static LANG: Mutex<Option<String>> = Mutex::new(None);
/// The language heard last time: the next start listens for it first, so a video
/// in the same language does not wait for the recognizer to switch over again.
static HEARD: Mutex<Option<String>> = Mutex::new(None);
type Speech = (String, std::sync::Arc<tinyasr::Models>, Vec<String>);
/// The speech model the subtitles listen with, kept between starts.
static SPEECH: Mutex<Option<Speech>> = Mutex::new(None);

fn status_ready(app: &AppHandle, s: &SubtitleSettings) -> bool {
    crate::asr::downloaded(app, group(s)) && model::missing_bytes(app, &needed(s)) == 0
}

fn speech_models(
    app: &AppHandle,
    name: &str,
) -> Result<(std::sync::Arc<tinyasr::Models>, Vec<String>), String> {
    let mut g = SPEECH.lock().map_err(|e| e.to_string())?;
    if let Some((n, m, l)) = g.as_ref()
        && n == name
    {
        return Ok((m.clone(), l.clone()));
    }
    let (m, l) = crate::asr::load_extra(app, name)?;
    *g = Some((name.to_string(), m.clone(), l.clone()));
    Ok((m, l))
}

pub fn status(app: &AppHandle) -> Status {
    let s = crate::settings::current(app).subtitles;
    let models = needed(&s);
    let asr_mb = if crate::asr::downloaded(app, group(&s)) {
        0
    } else {
        crate::asr::CATALOG
            .iter()
            .find(|(n, _, _)| *n == group(&s))
            .map(|(_, _, mb)| (*mb * 1.05) as u64)
            .unwrap_or(0)
    };
    let missing = model::missing_bytes(app, &models);
    let g = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    Status {
        running: g.is_some(),
        source: g.as_ref().map(|r| r.source),
        model_ready: missing == 0 && asr_mb == 0,
        download_mb: missing / 1_000_000 + asr_mb,
        // f16 weights: half of the .bin
        disk_mb: models.iter().map(|m| m.bytes()).sum::<u64>() / 2_000_000,
        lang: g
            .is_some()
            .then(|| LANG.lock().ok().and_then(|l| l.clone()))
            .flatten(),
        error: LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner()).clone(),
    }
}

pub fn running() -> bool {
    RUNNING.lock().map(|g| g.is_some()).unwrap_or(false)
}

fn emit_status(app: &AppHandle) {
    let _ = app.emit("subtitles://status", status(app));
}

fn set_error(e: Option<String>) {
    *LAST_ERROR.lock().unwrap_or_else(|e| e.into_inner()) = e;
}

/// Translates from the language being spoken into the target one, step by step;
/// models are loaded the first time a language needs them.
struct Router {
    dirs: HashMap<&'static str, PathBuf>,
    loaded: HashMap<&'static str, translate::Translator>,
    target: String,
    src: String,
}

impl Router {
    fn new(app: &AppHandle, target: &str) -> Router {
        Router {
            dirs: catalog::MODELS
                .iter()
                .map(|m| (m.id, model::dir(app, m)))
                .collect(),
            loaded: HashMap::new(),
            target: target.to_string(),
            src: "en".into(),
        }
    }

    #[cfg(test)]
    fn with_dirs(dirs: HashMap<&'static str, PathBuf>, target: &str) -> Router {
        Router {
            dirs,
            loaded: HashMap::new(),
            target: target.to_string(),
            src: "en".into(),
        }
    }

    fn model(&mut self, id: &'static str) -> Option<&mut translate::Translator> {
        if !self.loaded.contains_key(id) {
            let t0 = Instant::now();
            match translate::Translator::load(self.dirs.get(id)?) {
                Ok(t) => {
                    log::info!("subtitles: {id} loaded in {} ms", t0.elapsed().as_millis());
                    self.loaded.insert(id, t);
                }
                Err(e) => {
                    log::warn!("subtitles: {id}: {e}");
                    return None;
                }
            }
        }
        self.loaded.get_mut(id)
    }
}

impl Translate for Router {
    fn translate(&mut self, text: &str) -> String {
        let Some(steps) = catalog::route(&self.src, &self.target) else {
            return String::new();
        };
        let mut cur = text.to_string();
        for step in steps {
            let Some(t) = self.model(step.model) else {
                return String::new();
            };
            match t.translate(&cur, step.tag.as_deref()) {
                Ok(next) => cur = next,
                Err(e) => {
                    log::warn!("subtitles: {e}");
                    return String::new();
                }
            }
        }
        cur
    }
}

pub fn start(app: &AppHandle) -> Result<(), String> {
    let mut g = RUNNING.lock().map_err(|e| e.to_string())?;
    if g.is_some() {
        return Ok(());
    }
    let s = crate::settings::current(app).subtitles;
    if !status_ready(app, &s) {
        return Err("Сначала скачайте модели перевода в разделе «Субтитры»".into());
    }
    let (models, langs) = speech_models(app, group(&s))?;
    let router = Router::new(app, &s.target);
    *LANG.lock().unwrap_or_else(|e| e.into_inner()) = None;

    let (text_tx, text_rx) = mpsc::channel::<TextMsg>();
    let worker = {
        let app = app.clone();
        std::thread::Builder::new()
            .name("dictt-subtitles-mt".into())
            .spawn(move || translate_loop(&app, router, text_rx))
            .map_err(|e| e.to_string())?
    };

    let (asr_tx, asr_rx) = mpsc::channel::<AsrMsg>();
    let heard = HEARD.lock().ok().and_then(|h| h.clone());
    let asr = {
        let text_tx = text_tx.clone();
        std::thread::Builder::new()
            .name("dictt-subtitles-asr".into())
            .spawn(move || recognize(&models, langs, heard.as_deref(), asr_rx, text_tx))
            .map_err(|e| e.to_string())?
    };

    let feed = {
        let tx = asr_tx.clone();
        move |chunk: Vec<f32>| {
            let _ = tx.send(AsrMsg::Audio(chunk));
        }
    };
    let capture = match s.source {
        Source::System => SystemAudio::start(feed).map(Capture::System),
        Source::Microphone => {
            Recorder::start(&crate::settings::current(app).microphone, feed).map(Capture::Mic)
        }
    };
    let capture = match capture {
        Ok(c) => c,
        Err(e) => {
            let _ = asr_tx.send(AsrMsg::Stop);
            let _ = text_tx.send(TextMsg::Stop);
            let _ = asr.join();
            let _ = worker.join();
            return Err(e);
        }
    };
    *g = Some(Running {
        source: s.source,
        langs: (group(&s).to_string(), s.target.clone()),
        capture: Some(capture),
        asr_tx,
        asr: Some(asr),
        worker: Some(worker),
    });
    drop(g);
    log::info!(
        "subtitles started ({:?}, {} -> {})",
        s.source,
        group(&s),
        s.target
    );
    window::show(app, &s);
    Ok(())
}

pub fn stop(app: &AppHandle) {
    let Some(mut r) = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take() else {
        return;
    };
    r.capture.take();
    let _ = r.asr_tx.send(AsrMsg::Stop);
    // the recognizer tells the translator to stop once it is done
    if let Some(h) = r.asr.take() {
        let _ = h.join();
    }
    if let Some(h) = r.worker.take() {
        let _ = h.join();
    }
    window::hide(app);
    log::info!("subtitles stopped");
    emit_status(app);
}

/// Turns subtitles on or off; errors are shown in the settings window.
pub fn toggle(app: &AppHandle) {
    if running() {
        stop(app);
        return;
    }
    match start(app) {
        Ok(()) => set_error(None),
        Err(e) => {
            log::warn!("subtitles: {e}");
            set_error(Some(e.clone()));
            let _ = app.emit("subtitles://error", e);
            crate::tray::show_settings(app);
        }
    }
    emit_status(app);
}

/// tinyasr on its own session: the words being spoken go out as `Live`, finished phrases as `Commit`.
fn recognize(
    models: &tinyasr::Models,
    langs: Vec<String>,
    heard: Option<&str>,
    rx: Receiver<AsrMsg>,
    out: Sender<TextMsg>,
) {
    let refs: Vec<&str> = langs.iter().map(|s| s.as_str()).collect();
    // until the recognizer hears otherwise: the language heard last time, else English,
    // the most common language of videos
    let first = langs
        .iter()
        .find(|l| heard.is_some_and(|h| catalog::base(l) == h))
        .or_else(|| langs.iter().find(|l| catalog::base(l) == "en"))
        .or(langs.first())
        .cloned()
        .unwrap_or_default();
    let _ = out.send(TextMsg::Lang(catalog::base(&first).to_string()));
    let options = tinyasr::Options {
        start_lang: first,
        ..Default::default()
    };
    let mut session = tinyasr::Session::new(models, &refs, options);
    let pad = vec![0.0f32; tinyasr::SAMPLE_RATE as usize * 3 / 10];
    let handle = |events: Vec<tinyasr::Event>| {
        for e in events {
            match e {
                tinyasr::Event::Language(code) => {
                    let _ = out.send(TextMsg::Lang(catalog::base(&code).to_string()));
                }
                tinyasr::Event::Commit(words) => {
                    let mut text = String::new();
                    crate::asr::join_words(&words, &mut text);
                    let _ = out.send(TextMsg::Commit(text.trim().to_string()));
                }
                tinyasr::Event::Partial { open, tail } => {
                    let mut text = String::new();
                    crate::asr::join_words(&open, &mut text);
                    crate::asr::join_words(&tail, &mut text);
                    let _ = out.send(TextMsg::Live(text.trim().to_string()));
                }
                _ => {}
            }
        }
    };
    handle(session.push(&pad));
    loop {
        match rx.recv_timeout(IDLE_FEED) {
            Ok(AsrMsg::Audio(chunk)) => handle(session.push(&chunk)),
            Err(RecvTimeoutError::Timeout) => {
                handle(session.push(&pad));
            }
            Ok(AsrMsg::Stop) | Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    handle(session.push(&pad));
    handle(session.finish());
    let _ = out.send(TextMsg::Stop);
}

#[derive(Serialize, Clone)]
struct View {
    lines: Vec<Line>,
}

/// Translates finished phrases in order and the phrase being spoken when it changed enough;
/// stale live text is skipped, so translation never falls behind the speech.
fn translate_loop(app: &AppHandle, mut t: Router, rx: Receiver<TextMsg>) {
    let mut board = Board::new();
    let mut shown: Vec<Line> = vec![];
    let mut last_speech = Instant::now();
    // clears a preview left in the overlay
    let _ = app.emit_to("subtitles", "subtitles://text", View { lines: vec![] });
    let emit = |board: &Board, shown: &mut Vec<Line>| {
        let view = board.view();
        if view != *shown {
            *shown = view.clone();
            let _ = app.emit_to("subtitles", "subtitles://text", View { lines: view });
        }
    };
    loop {
        let first = match rx.recv_timeout(Duration::from_millis(500)) {
            Ok(m) => m,
            Err(RecvTimeoutError::Timeout) => {
                if !shown.is_empty() && last_speech.elapsed() >= QUIET {
                    board.clear();
                    emit(&board, &mut shown);
                }
                continue;
            }
            Err(RecvTimeoutError::Disconnected) => break,
        };
        // everything queued: commits in order, only the newest live text
        let mut live: Option<String> = None;
        let mut stop = false;
        for m in std::iter::once(first).chain(rx.try_iter()) {
            match m {
                TextMsg::Commit(text) => {
                    live = None;
                    if !text.is_empty() {
                        board.commit(&text, &mut t);
                        last_speech = Instant::now();
                        emit(&board, &mut shown);
                    }
                }
                TextMsg::Lang(lang) => {
                    log::info!("subtitles: language {lang}");
                    live = None;
                    t.src = lang.clone();
                    board.set_lang(&lang);
                    *HEARD.lock().unwrap_or_else(|e| e.into_inner()) = Some(lang.clone());
                    *LANG.lock().unwrap_or_else(|e| e.into_inner()) = Some(lang);
                    emit_status(app);
                }
                TextMsg::Live(text) => live = Some(text),
                TextMsg::Stop => stop = true,
            }
        }
        if let Some(text) = live {
            let now = Instant::now();
            if board.wants_live(&text, now) {
                if !text.is_empty() {
                    last_speech = now;
                }
                board.live(&text, &mut t, now);
                emit(&board, &mut shown);
            }
        }
        if stop {
            break;
        }
    }
    let _ = app.emit_to("subtitles", "subtitles://text", View { lines: vec![] });
}

// ---- shortcut ----

static SHORTCUT: Mutex<String> = Mutex::new(String::new());

/// The plugin with the handler; the shortcut itself is registered by `apply`.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let app = app.clone();
                // starting loads the model and opens audio: not on the event thread
                std::thread::spawn(move || toggle(&app));
            }
        })
        .build()
}

/// Applies saved settings: the shortcut, and the overlay's size when it is shown.
pub fn apply(app: &AppHandle, s: &SubtitleSettings) {
    let mut cur = SHORTCUT.lock().unwrap_or_else(|e| e.into_inner());
    if *cur != s.shortcut {
        let gs = app.global_shortcut();
        if !cur.is_empty() {
            let _ = gs.unregister(cur.as_str());
        }
        cur.clear();
        if !s.shortcut.is_empty() {
            match gs.register(s.shortcut.as_str()) {
                Ok(()) => *cur = s.shortcut.clone(),
                Err(e) => log::warn!("subtitles shortcut {}: {e}", s.shortcut),
            }
        }
    }
    drop(cur);
    let started = RUNNING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|r| (r.source, r.langs.clone()));
    match started {
        // another source or languages: start again (off the caller's thread, it may be the main one)
        Some((src, langs))
            if src != s.source || langs != (group(s).to_string(), s.target.clone()) =>
        {
            let app = app.clone();
            std::thread::spawn(move || {
                stop(&app);
                toggle(&app);
            });
        }
        Some(_) => window::place(app, s),
        None => {}
    }
    // other languages may need other models: the settings show what is left to download
    emit_status(app);
}

// ---- commands ----

#[tauri::command]
pub fn subtitles_status(app: AppHandle) -> Status {
    status(&app)
}

#[tauri::command]
pub async fn set_subtitles(app: AppHandle, on: bool) -> Result<Status, String> {
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if on {
            let r = start(&a);
            set_error(r.as_ref().err().cloned());
            emit_status(&a);
            r
        } else {
            stop(&a);
            Ok(())
        }
    })
    .await
    .map_err(|e| e.to_string())??;
    Ok(status(&app))
}

#[tauri::command]
pub async fn download_subtitles_model(app: AppHandle) -> Result<Status, String> {
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let s = crate::settings::current(&a).subtitles;
        crate::asr::ensure(&a, group(&s))?;
        model::download(&a, &needed(&s))
    })
        .await
        .map_err(|e| e.to_string())??;
    set_error(None);
    emit_status(&app);
    Ok(status(&app))
}

#[tauri::command]
pub async fn remove_subtitles_model(app: AppHandle) -> Result<Status, String> {
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        stop(&a);
        model::remove(&a)
    })
    .await
    .map_err(|e| e.to_string())??;
    emit_status(&app);
    Ok(status(&app))
}

/// A test line in the overlay while the font size is chosen.
#[tauri::command]
pub async fn preview_subtitles(app: AppHandle) {
    if running() {
        return;
    }
    let s = crate::settings::current(&app).subtitles;
    let a = app.clone();
    // window creation waits for the main thread: never on it
    let _ = tauri::async_runtime::spawn_blocking(move || window::show(&a, &s)).await;
    let _ = app.emit_to(
        "subtitles",
        "subtitles://text",
        View {
            lines: vec![Line {
                original: "This is how subtitles will look.".into(),
                text: "Так будут выглядеть субтитры.".into(),
                lang: "en".into(),
                live: false,
            }],
        },
    );
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        if !running() {
            window::hide(&app);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Speech in, translated lines out, at real-time pace; prints when each line appears.
    /// DICTT_OPUS: a folder with one folder per model id (config.json, source.spm, vocab.json and
    /// model.safetensors or the f16 weights); DICTT_ASR: a .tzf model; DICTT_SPEECH: f32le 16 kHz;
    /// DICTT_TARGET: "ru"; DICTT_EXPECT: a word the translation must contain.
    /// cargo test pipeline -- --ignored --nocapture
    #[test]
    #[ignore = "needs the speech and translation models"]
    fn pipeline_shows_translation_while_speaking() {
        let (Ok(opus), Ok(asr), Ok(speech)) = (
            std::env::var("DICTT_OPUS"),
            std::env::var("DICTT_ASR"),
            std::env::var("DICTT_SPEECH"),
        ) else {
            return;
        };
        let target = std::env::var("DICTT_TARGET").unwrap_or_else(|_| "ru".into());
        let mut dirs = HashMap::new();
        for m in catalog::MODELS {
            let d = Path::new(&opus).join(m.id);
            if d.join("model.safetensors").exists() && !d.join(translate::WEIGHTS).exists() {
                let t0 = Instant::now();
                translate::convert(&d.join("model.safetensors"), &d.join(translate::WEIGHTS))
                    .expect("converts");
                println!("{} converted in {} ms", m.id, t0.elapsed().as_millis());
            }
            dirs.insert(m.id, d);
        }
        let vad = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models/silero_vad.onnx");
        let mut models = tinyasr::Models::load(tinyasr::Files {
            asr: &std::fs::read(&asr).expect("asr model"),
            vad: &std::fs::read(vad).expect("vad"),
        })
        .expect("speech model");
        models.set_threads(2);
        let langs: Vec<String> = models.langs().iter().map(|s| s.to_string()).collect();
        let mut t = Router::with_dirs(dirs, &target);
        let bytes = std::fs::read(speech).expect("audio");
        let audio: Vec<f32> =
            bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();

        let (asr_tx, asr_rx) = mpsc::channel();
        let (text_tx, text_rx) = mpsc::channel();
        let heard = std::env::var("DICTT_HEARD").ok();
        let asr =
            std::thread::spawn(move || recognize(&models, langs, heard.as_deref(), asr_rx, text_tx));
        let start = Instant::now();
        let feeder = std::thread::spawn(move || {
            for (i, c) in audio.chunks(320).enumerate() {
                let due = Duration::from_millis(20 * i as u64);
                if let Some(wait) = due.checked_sub(start.elapsed()) {
                    std::thread::sleep(wait);
                }
                let _ = asr_tx.send(AsrMsg::Audio(c.to_vec()));
            }
            std::thread::sleep(Duration::from_millis(1500));
            let _ = asr_tx.send(AsrMsg::Stop);
        });

        let mut board = Board::new();
        let mut first: Option<Duration> = None;
        let mut finals = vec![];
        let mut worst = Duration::ZERO;
        let mut langs_heard = vec![];
        while let Ok(m) = text_rx.recv() {
            let mut live = None;
            let mut stop = false;
            for m in std::iter::once(m).chain(text_rx.try_iter()) {
                match m {
                    TextMsg::Lang(l) => {
                        println!("{:>6} ms  LANG {l}", start.elapsed().as_millis());
                        t.src = l.clone();
                        board.set_lang(&l);
                        langs_heard.push(l);
                        live = None;
                    }
                    TextMsg::Commit(text) if !text.is_empty() => {
                        let t0 = Instant::now();
                        board.commit(&text, &mut t);
                        worst = worst.max(t0.elapsed());
                        // one commit can end several sentences: keep each new one
                        for l in board.view().into_iter().filter(|l| !l.live) {
                            if !finals.contains(&l) {
                                println!("{:>6} ms  COMMIT {} | {}", start.elapsed().as_millis(), l.original, l.text);
                                finals.push(l);
                            }
                        }
                    }
                    TextMsg::Live(text) => live = Some(text),
                    TextMsg::Stop => stop = true,
                    _ => {}
                }
            }
            if let Some(text) = live
                && board.wants_live(&text, Instant::now())
            {
                let t0 = Instant::now();
                board.live(&text, &mut t, Instant::now());
                worst = worst.max(t0.elapsed());
                if let Some(l) = board.view().last()
                    && !l.text.is_empty()
                {
                    first.get_or_insert(start.elapsed());
                    println!("{:>6} ms  live  {} | {}", start.elapsed().as_millis(), l.original, l.text);
                }
            }
            if stop {
                break;
            }
        }
        feeder.join().unwrap();
        asr.join().unwrap();
        println!(
            "languages {langs_heard:?}, first translation at {first:?}, slowest step {worst:?} (includes model loading)"
        );
        assert!(!finals.is_empty(), "nothing recognized");
        if let Ok(word) = std::env::var("DICTT_EXPECT") {
            let all: String = finals.iter().map(|l| l.text.to_lowercase()).collect();
            assert!(all.contains(&word.to_lowercase()), "unexpected translation: {all}");
        }
        assert!(first.unwrap() < Duration::from_millis(4000));
    }
}
