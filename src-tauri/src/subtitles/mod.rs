//! Live subtitles: English speech (the computer's sound or the microphone) is recognized by tinyasr,
//! translated to Russian by a local Marian model and shown in an overlay at the bottom of the screen.
//! Nothing leaves the computer.
mod board;
mod model;
mod spm;
mod translate;
mod window;

use crate::audio::Recorder;
use crate::system_audio::SystemAudio;
use board::{Board, Line, Translate};
use serde::{Deserialize, Serialize};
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
    /// px, of the Russian line
    pub font_size: u32,
    /// show the English line above the translation
    pub original: bool,
    /// global shortcut that turns subtitles on and off ("Alt+Shift+KeyS"); empty = none
    pub shortcut: String,
}

impl Default for SubtitleSettings {
    fn default() -> Self {
        Self {
            source: Source::System,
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
    /// the translation model is downloaded
    pub model_ready: bool,
    pub model_mb: u64,
    pub error: Option<String>,
}

pub fn status(app: &AppHandle) -> Status {
    let g = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    Status {
        running: g.is_some(),
        source: g.as_ref().map(|r| r.source),
        model_ready: model::ready(app),
        model_mb: model::total_bytes() / 1_000_000,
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

impl Translate for translate::Translator {
    fn translate(&mut self, en: &str) -> String {
        match translate::Translator::translate(self, en) {
            Ok(ru) => ru,
            Err(e) => {
                log::warn!("subtitles: {e}");
                String::new()
            }
        }
    }
}

pub fn start(app: &AppHandle) -> Result<(), String> {
    let mut g = RUNNING.lock().map_err(|e| e.to_string())?;
    if g.is_some() {
        return Ok(());
    }
    if !model::ready(app) {
        return Err("Сначала скачайте модель перевода в разделе «Субтитры»".into());
    }
    let (models, langs) = crate::asr::active_for("en")
        .ok_or("Модель распознавания ещё загружается, попробуйте через пару секунд")?;
    let s = crate::settings::current(app).subtitles;

    // the model is loaded here, so a broken file is reported at once
    let t0 = Instant::now();
    let translator = translate::Translator::load(&model::dir(app))?;
    log::info!("subtitles: translator loaded in {} ms", t0.elapsed().as_millis());

    let (text_tx, text_rx) = mpsc::channel::<TextMsg>();
    let worker = {
        let app = app.clone();
        std::thread::Builder::new()
            .name("dictt-subtitles-mt".into())
            .spawn(move || translate_loop(&app, translator, text_rx))
            .map_err(|e| e.to_string())?
    };

    let (asr_tx, asr_rx) = mpsc::channel::<AsrMsg>();
    let asr = {
        let text_tx = text_tx.clone();
        std::thread::Builder::new()
            .name("dictt-subtitles-asr".into())
            .spawn(move || recognize(&models, langs, asr_rx, text_tx))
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
        capture: Some(capture),
        asr_tx,
        asr: Some(asr),
        worker: Some(worker),
    });
    drop(g);
    log::info!("subtitles started ({:?})", s.source);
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
    rx: Receiver<AsrMsg>,
    out: Sender<TextMsg>,
) {
    let refs: Vec<&str> = langs.iter().map(|s| s.as_str()).collect();
    let mut session = tinyasr::Session::new(models, &refs, tinyasr::Options::default());
    let pad = vec![0.0f32; tinyasr::SAMPLE_RATE as usize * 3 / 10];
    let handle = |events: Vec<tinyasr::Event>| {
        for e in events {
            match e {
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
fn translate_loop(app: &AppHandle, mut t: translate::Translator, rx: Receiver<TextMsg>) {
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
    let source = RUNNING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|r| r.source);
    match source {
        // another source: start again with it (off the caller's thread, it may be the main one)
        Some(src) if src != s.source => {
            let app = app.clone();
            std::thread::spawn(move || {
                stop(&app);
                toggle(&app);
            });
        }
        Some(_) => window::place(app, s),
        None => {}
    }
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
    tauri::async_runtime::spawn_blocking(move || model::download(&a))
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
                en: "This is how subtitles will look.".into(),
                ru: "Так будут выглядеть субтитры.".into(),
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

    /// Speech in, Russian lines out, at real-time pace; prints when each line appears.
    /// DICTT_MT=/path/opus-mt-en-ru DICTT_EN_SPEECH=/path/en-16k.f32 cargo test pipeline -- --ignored --nocapture
    #[test]
    #[ignore = "needs the speech and translation models"]
    fn pipeline_shows_russian_while_speaking() {
        let (Ok(mt), Ok(speech)) = (std::env::var("DICTT_MT"), std::env::var("DICTT_EN_SPEECH"))
        else {
            return;
        };
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
        crate::asr::load_files(&root.join("en-ru-uk.tzf"), &root.join("silero_vad.onnx"))
            .expect("speech model");
        let mut t = translate::Translator::load(Path::new(&mt)).expect("translation model");
        let bytes = std::fs::read(speech).expect("audio");
        let audio: Vec<f32> = bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();

        let (models, langs) = crate::asr::active_for("en").expect("english");
        let (asr_tx, asr_rx) = mpsc::channel();
        let (text_tx, text_rx) = mpsc::channel();
        let asr = std::thread::spawn(move || recognize(&models, langs, asr_rx, text_tx));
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
        let mut first_ru: Option<Duration> = None;
        let mut finals = vec![];
        let mut worst_lag = Duration::ZERO;
        while let Ok(m) = text_rx.recv() {
            let mut live = None;
            let mut stop = false;
            for m in std::iter::once(m).chain(text_rx.try_iter()) {
                match m {
                    TextMsg::Commit(text) if !text.is_empty() => {
                        let t0 = Instant::now();
                        board.commit(&text, &mut t);
                        worst_lag = worst_lag.max(t0.elapsed());
                        finals.push(board.view().last().cloned().unwrap());
                        println!("{:>6} ms  COMMIT {text}", start.elapsed().as_millis());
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
                worst_lag = worst_lag.max(t0.elapsed());
                if let Some(l) = board.view().last()
                    && !l.ru.is_empty()
                {
                    first_ru.get_or_insert(start.elapsed());
                    println!("{:>6} ms  live  {} | {}", start.elapsed().as_millis(), l.en, l.ru);
                }
            }
            if stop {
                break;
            }
        }
        feeder.join().unwrap();
        asr.join().unwrap();
        for l in board.view() {
            println!("SHOWN: {} | {}", l.en, l.ru);
        }
        println!("first Russian at {first_ru:?}, slowest translation {worst_lag:?}");
        assert!(!finals.is_empty(), "nothing recognized");
        let all: String = finals.iter().map(|l| l.ru.to_lowercase()).collect();
        assert!(all.contains("пятниц"), "unexpected translation: {all}");
        // the first words are on screen within ~2 s of speech starting
        assert!(first_ru.unwrap() < Duration::from_millis(2500));
        assert!(worst_lag < Duration::from_millis(1000));
    }
}
