//! Live subtitles: speech (the computer's sound or the microphone) is recognized by tinyasr, which
//! detects the language among those of the chosen model, translated by local Marian models
//! (directly or through English) into the chosen language and shown at the bottom of the screen.
//! Nothing leaves the computer.
mod board;
mod catalog;
mod lid;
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
    /// the tinyasr model whose languages are detected ("en-es-it-pt"), or "auto": the language
    /// is checked first, then the model that has it listens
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
            group: AUTO.into(),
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

/// The language is detected among these speech models' languages.
pub const AUTO: &str = "auto";
const AUTO_GROUPS: &[&str] = &["en-ru-uk", "en-es-it-pt"];

fn auto(s: &SubtitleSettings) -> bool {
    s.group == AUTO
}

/// The tinyasr models to listen with: the chosen one if it exists.
fn groups(s: &SubtitleSettings) -> Vec<&'static str> {
    if auto(s) {
        return AUTO_GROUPS.to_vec();
    }
    vec![crate::asr::CATALOG
        .iter()
        .find(|(n, _, _)| *n == s.group)
        .map(|(n, _, _)| *n)
        .unwrap_or("en-es-it-pt")]
}

fn group_langs(s: &SubtitleSettings) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for g in groups(s) {
        for (_, ls, _) in crate::asr::CATALOG.iter().filter(|(n, _, _)| *n == g) {
            for l in ls.iter() {
                if !out.iter().any(|o| o == l) {
                    out.push(l.to_string());
                }
            }
        }
    }
    out
}

/// Models to download: translation, and the language check in auto mode.
fn needed(s: &SubtitleSettings) -> Vec<&'static catalog::Model> {
    let mut out = catalog::needed(&group_langs(s), &s.target);
    if auto(s) {
        out.push(&catalog::LID);
    }
    out
}

static LANG: Mutex<Option<String>> = Mutex::new(None);
/// The language heard last time: the next start listens for it first, so a video
/// in the same language does not wait for the recognizer to switch over again.
static HEARD: Mutex<Option<String>> = Mutex::new(None);
type Speech = Vec<(String, std::sync::Arc<tinyasr::Models>, Vec<String>)>;
/// The speech models the subtitles listened with last, kept between starts.
static SPEECH: Mutex<Speech> = Mutex::new(Vec::new());

fn status_ready(app: &AppHandle, s: &SubtitleSettings) -> bool {
    groups(s).iter().all(|g| crate::asr::downloaded(app, g))
        && model::missing_bytes(app, &needed(s)) == 0
}

fn voices(app: &AppHandle, s: &SubtitleSettings) -> Result<Vec<Voice>, String> {
    let mut cache = SPEECH.lock().map_err(|e| e.to_string())?;
    let mut kept: Speech = vec![];
    for name in groups(s) {
        let found = cache.iter().find(|(n, _, _)| n == name).cloned();
        let entry = match found {
            Some(e) => e,
            None => {
                let (m, l) = crate::asr::load_extra(app, name)?;
                (name.to_string(), m, l)
            }
        };
        kept.push(entry);
    }
    *cache = kept;
    Ok(cache
        .iter()
        .map(|(_, models, langs)| Voice {
            models: models.clone(),
            langs: langs.clone(),
        })
        .collect())
}

pub fn status(app: &AppHandle) -> Status {
    let s = crate::settings::current(app).subtitles;
    let models = needed(&s);
    let asr_mb: u64 = groups(&s)
        .iter()
        .filter(|g| !crate::asr::downloaded(app, g))
        .filter_map(|g| crate::asr::CATALOG.iter().find(|(n, _, _)| n == g))
        .map(|(_, _, mb)| (*mb * 1.05) as u64)
        .sum();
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

impl Router {
    /// Loads the models from the language being spoken, before its first phrase needs them.
    fn warm(&mut self) {
        for step in catalog::route(&self.src, &self.target).unwrap_or_default() {
            self.model(step.model);
        }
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
    let voices = voices(app, &s)?;
    let lid = if auto(&s) {
        Some(lid::Lid::load(&model::dir(app, &catalog::LID))?)
    } else {
        None
    };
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
            .spawn(move || recognize(voices, lid, heard.as_deref(), asr_rx, text_tx))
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
        langs: (s.group.clone(), s.target.clone()),
        capture: Some(capture),
        asr_tx,
        asr: Some(asr),
        worker: Some(worker),
    });
    drop(g);
    log::info!(
        "subtitles started ({:?}, {} -> {})",
        s.source,
        s.group,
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

/// A speech model to listen with and its languages.
struct Voice {
    models: std::sync::Arc<tinyasr::Models>,
    langs: Vec<String>,
}

/// Loudness above which a chunk counts as speech for the language check.
const VOICED_RMS: f32 = 0.01;
/// Speech the language check looks at, and how much new speech starts the next check.
const LID_WINDOW: usize = tinyasr::SAMPLE_RATE as usize * 4;
const LID_FIRST: usize = tinyasr::SAMPLE_RATE as usize * 3 / 2;
const LID_STEP_SURE: usize = tinyasr::SAMPLE_RATE as usize * 3;
const LID_STEP_UNSURE: usize = tinyasr::SAMPLE_RATE as usize * 3 / 2;
/// Audio since the last finished phrase, replayed into a new session: at most this.
const REPLAY_MAX: usize = tinyasr::SAMPLE_RATE as usize * 20;

/// What the language checks have decided: a language is taken when it is likely enough,
/// and a change of language when it is very likely or heard twice in a row.
#[derive(Default)]
struct LangVote {
    sure: Option<String>,
    last: Option<String>,
}

impl LangVote {
    /// The language to switch to, if any.
    fn hear(&mut self, lang: &str, p: f32) -> Option<String> {
        let again = self.last.as_deref() == Some(lang);
        self.last = Some(lang.to_string());
        let take = match self.sure.as_deref() {
            Some(cur) if cur == lang => false,
            Some(_) => p >= 0.8 || (again && p >= 0.4),
            None => p >= 0.6 || (again && p >= 0.3),
        };
        if take {
            self.sure = Some(lang.to_string());
        }
        take.then(|| lang.to_string())
    }
}

/// Runs the language checks off the recognizer's thread: speech in, (language, probability) out.
fn spawn_lid(mut lid: lid::Lid, allowed: Vec<String>) -> (Sender<Vec<f32>>, Receiver<(String, f32)>) {
    let (tx, rx) = mpsc::channel::<Vec<f32>>();
    let (out_tx, out_rx) = mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("dictt-subtitles-lid".into())
        .spawn(move || {
            let allowed: Vec<&str> = allowed.iter().map(|s| s.as_str()).collect();
            // the first run is slower: done on silence while nothing waits for it
            let _ = lid.detect(&[0.0; tinyasr::SAMPLE_RATE as usize], &allowed);
            while let Ok(pcm) = rx.recv() {
                let t0 = Instant::now();
                match lid.detect(&pcm, &allowed) {
                    Ok(r) => {
                        log::info!(
                            "subtitles: speech sounds like {} ({:.2}), {} ms",
                            r.0,
                            r.1,
                            t0.elapsed().as_millis()
                        );
                        if out_tx.send(r).is_err() {
                            break;
                        }
                    }
                    Err(e) => log::warn!("subtitles: {e}"),
                }
            }
        });
    (tx, out_rx)
}

/// A recognition with `v`, in `only` that language or in any of its own.
fn open<'a>(v: &'a Voice, only: Option<&str>, start: &str) -> tinyasr::Session<'a> {
    let refs: Vec<&str> = match only {
        Some(l) => vec![l],
        None => v.langs.iter().map(|s| s.as_str()).collect(),
    };
    let options = tinyasr::Options {
        start_lang: start.to_string(),
        ..Default::default()
    };
    tinyasr::Session::new(&v.models, &refs, options)
}

/// tinyasr on its own session: the words being spoken go out as `Live`, finished phrases as `Commit`.
/// With a language check (`lid`), it picks the speech model and the one language to listen for,
/// and starts a new session when the language changes; without, tinyasr picks among the
/// languages of the one voice by itself.
fn recognize(
    voices: Vec<Voice>,
    lid: Option<lid::Lid>,
    heard: Option<&str>,
    rx: Receiver<AsrMsg>,
    out: Sender<TextMsg>,
) {
    let Some(first_voice) = voices
        .iter()
        .position(|v| heard.is_some_and(|h| v.langs.iter().any(|l| catalog::base(l) == h)))
        .or((!voices.is_empty()).then_some(0))
    else {
        let _ = out.send(TextMsg::Stop);
        return;
    };
    // until the language is known: the one heard last time, else English, the most common in videos
    let langs = &voices[first_voice].langs;
    let first = langs
        .iter()
        .find(|l| heard.is_some_and(|h| catalog::base(l) == h))
        .or_else(|| langs.iter().find(|l| catalog::base(l) == "en"))
        .or(langs.first())
        .cloned()
        .unwrap_or_default();
    let mut session = open(&voices[first_voice], None, &first);

    let lid = lid.map(|l| {
        let mut allowed: Vec<String> = voices
            .iter()
            .flat_map(|v| v.langs.iter().map(|l| catalog::base(l).to_string()))
            .collect();
        allowed.sort();
        allowed.dedup();
        spawn_lid(l, allowed)
    });
    // with the language check and no language heard before, nothing is shown until it has
    // spoken: no text in a wrong language. With one heard before, text comes at once, most
    // likely in the right language, and is redone if not.
    let mut mute = lid.is_some() && heard.is_none();
    if !mute {
        let _ = out.send(TextMsg::Lang(catalog::base(&first).to_string()));
    }
    let mut vote = LangVote::default();
    let mut voiced: Vec<f32> = vec![];
    let mut voiced_new = 0usize;
    let mut checking = false;
    let mut checks = 0;
    // the audio since the last phrase shown as finished
    let mut replay: Vec<f32> = vec![];

    let pad = vec![0.0f32; tinyasr::SAMPLE_RATE as usize * 3 / 10];
    // returns whether a phrase was finished
    let handle = |events: Vec<tinyasr::Event>, mute: bool| {
        let mut committed = false;
        for e in events {
            if mute {
                continue;
            }
            match e {
                tinyasr::Event::Language(code) => {
                    let _ = out.send(TextMsg::Lang(catalog::base(&code).to_string()));
                }
                tinyasr::Event::Commit(words) => {
                    committed = true;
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
        committed
    };
    handle(session.push(&pad), mute);
    loop {
        let chunk = match rx.recv_timeout(IDLE_FEED) {
            Ok(AsrMsg::Audio(chunk)) => chunk,
            Err(RecvTimeoutError::Timeout) => pad.clone(),
            Ok(AsrMsg::Stop) | Err(RecvTimeoutError::Disconnected) => break,
        };
        if let Some((lid_tx, lid_rx)) = &lid {
            let rms = (chunk.iter().map(|x| x * x).sum::<f32>() / chunk.len().max(1) as f32).sqrt();
            if rms > VOICED_RMS {
                voiced.extend_from_slice(&chunk);
                voiced_new += chunk.len();
                if voiced.len() > LID_WINDOW {
                    voiced.drain(..voiced.len() - LID_WINDOW);
                }
            }
            let step = match vote.sure {
                None if checks == 0 => LID_FIRST,
                None => LID_STEP_UNSURE,
                Some(_) => LID_STEP_SURE,
            };
            if !checking && voiced_new >= step {
                checking = lid_tx.send(voiced.clone()).is_ok();
                voiced_new = 0;
            }
            let mut switch = None;
            if let Ok((lang, p)) = lid_rx.try_recv() {
                checking = false;
                checks += 1;
                switch = vote.hear(&lang, p);
                // never sure after several checks (music, noise): the last guess it is
                if switch.is_none() && vote.sure.is_none() && checks >= 4 {
                    vote.sure = Some(lang.clone());
                    switch = Some(lang);
                }
            }
            replay.extend_from_slice(&chunk);
            if replay.len() > REPLAY_MAX {
                replay.drain(..replay.len() - REPLAY_MAX);
            }
            if let Some(lang) = switch
                && let Some(v) = voices
                    .iter()
                    .position(|v| v.langs.iter().any(|l| catalog::base(l) == lang))
            {
                let code = voices[v]
                    .langs
                    .iter()
                    .find(|l| catalog::base(l) == lang)
                    .cloned()
                    .unwrap_or(lang.clone());
                log::info!("subtitles: listening for {code}");
                mute = false;
                let _ = out.send(TextMsg::Lang(lang));
                // one language only: the recognizer no longer wanders off to a similar one
                session = open(&voices[v], Some(&code), &code);
                // a new session starts with a moment of silence, like the first one: without it
                // words of the replayed phrase get lost
                handle(session.push(&pad), false);
                // the phrase being spoken, heard again in the right language
                if handle(session.push(&replay), false) {
                    replay.clear();
                }
                continue;
            }
            if handle(session.push(&chunk), mute) {
                replay.clear();
            }
            continue;
        }
        handle(session.push(&chunk), false);
    }
    handle(session.push(&pad), false);
    handle(session.finish(), false);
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
                    t.warm();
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
            if src != s.source || langs != (s.group.clone(), s.target.clone()) =>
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
        for g in groups(&s) {
            crate::asr::ensure(&a, g)?;
        }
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
        let vad = std::fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../models/silero_vad.onnx"),
        )
        .expect("vad");
        let voices: Vec<Voice> = asr
            .split(',')
            .map(|path| {
                let mut models = tinyasr::Models::load(tinyasr::Files {
                    asr: &std::fs::read(path).expect("asr model"),
                    vad: &vad,
                })
                .expect("speech model");
                models.set_threads(2);
                let langs = models.langs().iter().map(|s| s.to_string()).collect();
                Voice {
                    models: std::sync::Arc::new(models),
                    langs,
                }
            })
            .collect();
        // DICTT_LID: a folder with the language check (whisper config.json, added_tokens.json,
        // model.safetensors or the f16 weights); without it tinyasr picks the language itself
        let lid = std::env::var("DICTT_LID").ok().map(|d| {
            let d = Path::new(&d);
            if !d.join(lid::WEIGHTS).exists() {
                lid::convert(&d.join("model.safetensors"), &d.join(lid::WEIGHTS)).unwrap();
            }
            lid::Lid::load(d).expect("language check")
        });
        let mut t = Router::with_dirs(dirs, &target);
        let bytes = std::fs::read(speech).expect("audio");
        let audio: Vec<f32> =
            bytes.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)).collect();

        let (asr_tx, asr_rx) = mpsc::channel();
        let (text_tx, text_rx) = mpsc::channel();
        let heard = std::env::var("DICTT_HEARD").ok().filter(|h| !h.is_empty());
        let asr = std::thread::spawn(move || recognize(voices, lid, heard.as_deref(), asr_rx, text_tx));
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
                        t.warm();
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
        // the first start waits for the language check: about 2 s of speech
        assert!(first.unwrap() < Duration::from_millis(5000));
    }
}
