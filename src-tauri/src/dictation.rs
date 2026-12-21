//! The dictation state machine: hotkey -> record -> recognize -> dictionary -> insert.
//! Methods must not be called from the main thread (window / menu calls inside can wait for it).
use crate::asr::{self, AsrSession};
use crate::audio::{self, Recorder};
use crate::live::LiveTyper;
use crate::{ai, history, hotkey, hud, insert, permissions, settings, tray};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DState {
    Idle,
    Listening,
    Processing,
    Done,
    Error,
    Cancelled,
}

impl DState {
    fn as_str(self) -> &'static str {
        match self {
            DState::Idle => "idle",
            DState::Listening => "listening",
            DState::Processing => "processing",
            DState::Done => "done",
            DState::Error => "error",
            DState::Cancelled => "cancelled",
        }
    }
}

#[derive(Serialize, Clone)]
struct StatePayload {
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
}

struct Active {
    rec: Recorder,
    asr: AsrSession,
    live: Option<LiveTyper>,
    /// when the microphone opened: speaking time for the stats
    started: Instant,
    /// text selected when dictation began: the speech is a request to change it
    selected: Option<String>,
}

struct Inner {
    state: DState,
    active: Option<Active>,
    last_text: Option<String>,
    generation: u64,
}

pub struct Dictation {
    app: AppHandle,
    inner: Mutex<Inner>,
}

pub fn get(app: &AppHandle) -> Arc<Dictation> {
    app.state::<Arc<Dictation>>().inner().clone()
}

impl Dictation {
    pub fn new(app: AppHandle) -> Arc<Self> {
        Arc::new(Self {
            app,
            inner: Mutex::new(Inner {
                state: DState::Idle,
                active: None,
                last_text: None,
                generation: 0,
            }),
        })
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn is_idle(&self) -> bool {
        matches!(
            self.lock().state,
            DState::Idle | DState::Done | DState::Error | DState::Cancelled
        )
    }

    pub fn last_text(&self) -> Option<String> {
        self.lock().last_text.clone()
    }

    fn set_state(&self, g: &mut Inner, st: DState, message: Option<&str>) {
        g.state = st;
        let _ = self.app.emit(
            "dictation://state",
            StatePayload {
                state: st.as_str(),
                message: message.map(String::from),
            },
        );
        hotkey::set_active(st == DState::Listening);
        let text = match st {
            DState::Listening => Some("Слушаю…"),
            DState::Processing => Some("Обрабатываю…"),
            _ => None,
        };
        tray::set_status(&self.app, text);
        tray::set_listening(st == DState::Listening);
    }

    /// Shows an error and schedules the HUD to hide.
    fn fail(self: &Arc<Self>, g: &mut Inner, message: &str) {
        log::warn!("dictation error: {message}");
        hud::show(&self.app);
        self.set_state(g, DState::Error, Some(message));
        self.schedule_hide(g.generation, 900);
    }

    fn schedule_hide(self: &Arc<Self>, generation: u64, ms: u64) {
        let me = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(ms));
            let mut g = me.lock();
            if g.generation == generation
                && matches!(g.state, DState::Done | DState::Error | DState::Cancelled)
            {
                me.set_state(&mut g, DState::Idle, None);
                drop(g);
                std::thread::sleep(Duration::from_millis(300));
                if me.lock().generation == generation {
                    hud::hide(&me.app);
                }
            }
        });
    }

    pub fn toggle(self: &Arc<Self>) {
        let listening = self.lock().state == DState::Listening;
        if listening { self.stop() } else { self.start() }
    }

    /// Starts a microphone check only while no dictation runs. Both sides decide under the
    /// dictation lock, so a hotkey press at the same moment cannot open the microphone twice.
    pub fn begin_mic_test(&self, id: String) -> Result<audio::MicrophoneTest, String> {
        let g = self.lock();
        if matches!(g.state, DState::Listening | DState::Processing) {
            return Err("Сначала завершите текущую диктовку.".into());
        }
        audio::MicrophoneTest::begin(id)
    }

    pub fn start(self: &Arc<Self>) {
        let mut g = self.lock();
        if audio::microphone_test_running() {
            hotkey::set_active(false);
            return;
        }
        if matches!(g.state, DState::Listening | DState::Processing) {
            return;
        }
        g.generation += 1;
        crate::learn::cancel();
        let s = settings::current(&self.app);
        if !asr::ready(&s.language) {
            self.fail(&mut g, "Модель ещё загружается");
            return;
        }
        // «правка выделенного»: read what is selected before anything is typed over it
        let selected = if s.ai.enabled && s.ai.edit && permissions::accessibility(false) {
            crate::learn::selection()
        } else {
            None
        };
        if selected.is_some() {
            log::info!("editing the selected text");
        }
        // GigaAM gives no partial words: live typing would only type the whole text key by key at the end
        let live = if selected.is_none()
            && s.live_typing
            && !crate::gigaam::serves(&s.language)
            && permissions::accessibility(false)
        {
            LiveTyper::start()
        } else {
            None
        };
        let live_sink = live.as_ref().map(|l| l.sink());
        let dict = s.dictionary.clone();
        let app = self.app.clone();
        let Some(asr) = AsrSession::start(&s.language, move |text| {
            if let Some(sink) = &live_sink {
                sink.set(
                    insert::apply_dictionary(text.trim(), &dict)
                        .trim()
                        .to_string(),
                );
            }
            let _ = app.emit("dictation://partial", serde_json::json!({ "text": text }));
        }) else {
            self.fail(&mut g, "Не удалось запустить распознавание");
            return;
        };
        let sink = asr.sink();
        let app = self.app.clone();
        let (mut last, mut peak) = (Instant::now(), 0.0f32);
        let rec = Recorder::start(&s.microphone, move |chunk| {
            peak = peak.max((audio::rms(&chunk) * 7.0).min(1.0));
            if last.elapsed() >= Duration::from_millis(33) {
                let _ = app.emit("dictation://level", serde_json::json!({ "level": peak }));
                (last, peak) = (Instant::now(), 0.0);
            }
            sink.push(chunk);
        });
        match rec {
            Ok(rec) => {
                g.active = Some(Active {
                    rec,
                    asr,
                    live,
                    started: Instant::now(),
                    selected,
                });
                hud::show(&self.app);
                self.set_state(&mut g, DState::Listening, None);
                crate::sound::play(&self.app, crate::sound::Cue::Start);
            }
            Err(e) => {
                asr.cancel();
                if let Some(l) = live {
                    l.cancel();
                }
                self.fail(&mut g, &e);
            }
        }
    }

    pub fn cancel(self: &Arc<Self>) {
        let mut g = self.lock();
        if g.state != DState::Listening {
            return;
        }
        if let Some(a) = g.active.take() {
            drop(a.rec);
            a.asr.cancel();
            if let Some(l) = a.live {
                // Esc means "insert nothing": erase what was typed live
                std::thread::spawn(move || l.cancel());
            }
        }
        self.set_state(&mut g, DState::Cancelled, None);
        crate::sound::play(&self.app, crate::sound::Cue::Stop);
        self.schedule_hide(g.generation, 0);
    }

    pub fn stop(self: &Arc<Self>) {
        let (active, generation) = {
            let mut g = self.lock();
            if g.state != DState::Listening {
                return;
            }
            let a = g.active.take();
            self.set_state(&mut g, DState::Processing, None);
            crate::sound::play(&self.app, crate::sound::Cue::Stop);
            (a, g.generation)
        };
        let me = self.clone();
        std::thread::spawn(move || {
            let (text, live, spoke, selected) = match active {
                Some(Active {
                    rec,
                    asr,
                    live,
                    started,
                    selected,
                }) => {
                    let spoke = started.elapsed();
                    drop(rec);
                    (asr.finish(), live, spoke, selected)
                }
                None => (String::new(), None, Duration::ZERO, None),
            };
            me.complete(text, live, generation, spoke, selected);
        });
    }

    fn complete(
        self: &Arc<Self>,
        raw: String,
        live: Option<LiveTyper>,
        generation: u64,
        spoke: Duration,
        selected: Option<String>,
    ) {
        let s = settings::current(&self.app);
        log::info!("recognized {} chars", raw.trim().chars().count());
        let mut text = insert::apply_dictionary(raw.trim(), &s.dictionary)
            .trim()
            .to_string();
        // AI post-processing runs without the lock; any failure falls back to the raw text
        if let Some(sel) = selected.filter(|_| !text.is_empty()) {
            // the speech is a request: on failure insert nothing, the selection stays as it was
            match ai::edit(&s, &sel, &text) {
                Ok(t) => text = t,
                Err(e) => {
                    log::warn!("editing the selection failed: {e}");
                    let mut g = self.lock();
                    if g.generation == generation {
                        self.fail(&mut g, "Не удалось изменить выделенное");
                    }
                    return;
                }
            }
        } else if s.ai.enabled && !text.is_empty() {
            // the app the text goes into decides the mode (Mail: a letter, Cursor: a task)
            let target = crate::apps::frontmost().map(|a| a.id);
            match ai::process(&s, &text, target.as_deref()) {
                Ok(t) => text = t,
                Err(e) => log::warn!("ai processing failed, using raw text: {e}"),
            }
        }
        // live mode: the text is already in the field, only fix the final tail
        let live_result = live.map(|l| l.finish(text.clone()));
        let mut g = self.lock();
        if g.generation != generation {
            return;
        }
        if text.is_empty() {
            self.fail(&mut g, "Не расслышал");
            return;
        }
        g.last_text = Some(text.clone());
        if !permissions::accessibility(false) {
            let _ = insert::copy_to_clipboard(&text);
            self.fail(&mut g, "Текст в буфере обмена: дайте доступ в Настройках");
            return;
        }
        // release the lock: paste sleeps, and the lock is taken again right below
        drop(g);
        let result = match live_result {
            Some(r) => r,
            None => insert::paste(&text, s.restore_clipboard),
        };
        let mut g = self.lock();
        if g.generation != generation {
            return;
        }
        match result {
            Ok(()) => {
                let _ = self
                    .app
                    .emit("dictation://inserted", serde_json::json!({ "text": text }));
                self.set_state(&mut g, DState::Done, None);
                self.schedule_hide(generation, 300);
                if s.learn {
                    crate::learn::watch(&self.app, text.clone());
                }
                // history has its own locks: never touch it while holding the dictation lock
                drop(g);
                crate::stats::record(&self.app, &text, spoke);
                if s.history_enabled {
                    let entry = history::add(&self.app, history::Kind::Dictated, &text);
                    let _ = self.app.emit("history://added", entry);
                }
            }
            Err(e) => {
                log::error!("paste failed: {e}");
                let _ = insert::copy_to_clipboard(&text);
                self.fail(&mut g, "Не удалось вставить, текст в буфере обмена");
            }
        }
    }
}
