//! Global hotkey: platform listener thread -> hold / double-tap state machine -> `Action`s.
use crate::settings::{Hotkey, Mode, Settings};
use std::collections::HashSet;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(target_os = "macos")]
pub use macos::input_monitoring as macos_input_monitoring;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
use windows as platform;

#[cfg(target_os = "macos")]
const ESC: u32 = 53;
#[cfg(not(target_os = "macos"))]
const ESC: u32 = 0x1B;
const HOLD_MS: u64 = 200;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Start,
    Stop,
    Cancel,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    None,
    Hold,
    Tap,
}

struct State {
    code: u32,
    mode: Mode,
    double_tap: Duration,
    esc_cancels: bool,
    down: bool,
    down_at: Instant,
    generation: u64,
    last_tap: Option<Instant>,
    active: bool,
    kind: Kind,
    swallow_up: bool,
    capture: Option<Sender<Hotkey>>,
    /// Modifier families the main key needs (see `family`).
    mods: Vec<u32>,
    /// Keys held right now.
    pressed: HashSet<u32>,
    /// Keys pressed during a capture, in order.
    captured: Vec<u32>,
}

pub struct Hub {
    st: Mutex<State>,
    out: Box<dyn Fn(Action) + Send + Sync>,
}

static HUB: OnceLock<Arc<Hub>> = OnceLock::new();
/// The hotkey's code, readable from the OS hook without taking locks.
static CODE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(u32::MAX);

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) fn is_hotkey(code: u32) -> bool {
    CODE.load(std::sync::atomic::Ordering::Relaxed) == code
}

pub fn start(settings: &Settings, out: impl Fn(Action) + Send + Sync + 'static) {
    CODE.store(settings.hotkey.code, std::sync::atomic::Ordering::Relaxed);
    let hub = Arc::new(Hub {
        st: Mutex::new(State {
            code: settings.hotkey.code,
            mode: settings.mode,
            double_tap: Duration::from_millis(settings.double_tap_ms as u64),
            esc_cancels: settings.esc_cancels,
            down: false,
            down_at: Instant::now(),
            generation: 0,
            last_tap: None,
            active: false,
            kind: Kind::None,
            swallow_up: false,
            capture: None,
            mods: families(&settings.hotkey.mods),
            pressed: HashSet::new(),
            captured: Vec::new(),
        }),
        out: Box::new(out),
    });
    if HUB.set(hub.clone()).is_ok() {
        // The OS callback must return at once (Windows drops a slow low-level hook,
        // macOS disables a slow tap), so key handling runs on its own thread.
        let (tx, rx) = mpsc::channel::<(u32, bool)>();
        let _ = std::thread::Builder::new()
            .name("dictt-hotkey-hub".into())
            .spawn(move || {
                for (code, down) in rx {
                    hub.key_event(code, down);
                }
            });
        platform::spawn(move |code, down| {
            let _ = tx.send((code, down));
        });
    }
}

pub fn configure(s: &Settings) {
    if CODE.swap(s.hotkey.code, std::sync::atomic::Ordering::Relaxed) != s.hotkey.code {
        log::info!("hotkey set to code {} ({})", s.hotkey.code, s.hotkey.label);
    }
    if let Some(h) = HUB.get()
        && let Ok(mut st) = h.st.lock()
    {
        st.code = s.hotkey.code;
        st.mods = families(&s.hotkey.mods);
        st.mode = s.mode;
        st.double_tap = Duration::from_millis(s.double_tap_ms as u64);
        st.esc_cancels = s.esc_cancels;
        st.down = false;
        st.last_tap = None;
    }
}

/// Keeps the state machine in sync with the dictation state (true while listening).
pub fn set_active(active: bool) {
    if let Some(h) = HUB.get()
        && let Ok(mut st) = h.st.lock()
    {
        if active && !st.active {
            st.kind = Kind::Tap;
        } else if !active {
            st.kind = Kind::None;
        }
        st.active = active;
    }
}

/// Waits for the next pressed key (also lone modifiers), 10 s timeout.
pub fn capture(timeout: Duration) -> Result<Hotkey, String> {
    let hub = HUB.get().ok_or("hotkey listener is not running")?;
    let (tx, rx) = mpsc::channel();
    {
        let mut st = hub.st.lock().map_err(|e| e.to_string())?;
        st.capture = Some(tx);
        st.captured.clear();
    }
    log::info!("hotkey capture: waiting for a key");
    let r = rx
        .recv_timeout(timeout)
        .map_err(|_| "Время вышло".to_string());
    if let Ok(mut st) = hub.st.lock() {
        st.capture = None;
    }
    match &r {
        Ok(h) => log::info!("hotkey capture: got code {} ({})", h.code, h.label),
        Err(_) => log::warn!("hotkey capture: no key from the system hook"),
    }
    r
}

/// Stops a running capture (the settings window caught the key itself).
pub fn cancel_capture() {
    if let Some(hub) = HUB.get()
        && let Ok(mut st) = hub.st.lock()
    {
        st.capture = None;
    }
}

pub fn label(code: u32) -> String {
    platform::label(code)
}

/// Left and right variants of a modifier count as the same key in a combination.
fn family(code: u32) -> u32 {
    platform::family(code)
}

fn families(codes: &[u32]) -> Vec<u32> {
    codes.iter().map(|c| family(*c)).collect()
}

/// A hotkey from keys pressed together: the last one is the main key, the rest are held with it.
pub fn from_codes(codes: &[u32]) -> Hotkey {
    let (code, mods) = codes.split_last().map(|(c, m)| (*c, m.to_vec())).unwrap_or((0, vec![]));
    let label = if mods.is_empty() {
        label(code)
    } else {
        mods.iter()
            .chain(std::iter::once(&code))
            .map(|c| platform::short_label(*c))
            .collect::<Vec<_>>()
            .join(" + ")
    };
    Hotkey { code, label, mods }
}

impl Hub {
    fn key_event(self: &Arc<Self>, code: u32, down: bool) {
        let action = {
            let Ok(mut st) = self.st.lock() else { return };
            if down {
                st.pressed.insert(code);
            } else {
                st.pressed.remove(&code);
            }
            // capture: collect keys while they go down, finish on the first release
            if st.capture.is_some() {
                if down {
                    if !st.captured.contains(&code) {
                        st.captured.push(code);
                    }
                } else if !st.captured.is_empty()
                    && let Some(tx) = st.capture.take()
                {
                    let keys = std::mem::take(&mut st.captured);
                    let _ = tx.send(from_codes(&keys));
                }
                return;
            }
            let held = |st: &State| {
                let fams: HashSet<u32> = st.pressed.iter().map(|c| family(*c)).collect();
                st.mods.iter().all(|m| fams.contains(m))
            };
            if code == ESC && down && st.esc_cancels && st.active && st.code != ESC {
                Some(Action::Cancel)
            } else if down && code == st.code {
                if st.down || !held(&st) {
                    None
                } else {
                    st.down = true;
                    self.on_down(&mut st)
                }
            } else if !down && st.down && (code == st.code || st.mods.contains(&family(code))) {
                // releasing the main key or any key of the combination ends the press
                st.down = false;
                Self::on_up(&mut st)
            } else {
                None
            }
        };
        if let Some(a) = action {
            (self.out)(a);
        }
    }

    fn begin(st: &mut State, kind: Kind) -> Option<Action> {
        st.active = true;
        st.kind = kind;
        Some(Action::Start)
    }

    fn on_down(self: &Arc<Self>, st: &mut State) -> Option<Action> {
        if st.active {
            if st.kind == Kind::Tap {
                st.swallow_up = true;
                return Some(Action::Stop);
            }
            return None;
        }
        st.down_at = Instant::now();
        st.generation += 1;
        match st.mode {
            Mode::Hold => Self::begin(st, Kind::Hold),
            Mode::Tap => None,
            Mode::Both => {
                let (hub, generation) = (self.clone(), st.generation);
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(HOLD_MS));
                    let a = match hub.st.lock() {
                        Ok(mut st) if st.down && st.generation == generation && !st.active => {
                            Self::begin(&mut st, Kind::Hold)
                        }
                        _ => None,
                    };
                    if let Some(a) = a {
                        (hub.out)(a);
                    }
                });
                None
            }
        }
    }

    fn on_up(st: &mut State) -> Option<Action> {
        if st.swallow_up {
            st.swallow_up = false;
            return None;
        }
        let short = st.down_at.elapsed() < Duration::from_millis(HOLD_MS);
        if st.active && st.kind == Kind::Hold {
            // in plain hold mode a press shorter than 200 ms does not count
            return Some(if short && st.mode == Mode::Hold {
                Action::Cancel
            } else {
                Action::Stop
            });
        }
        let tap_like = st.mode == Mode::Tap || (st.mode == Mode::Both && short);
        if !tap_like || st.active {
            return None;
        }
        let now = Instant::now();
        match st.last_tap.take() {
            Some(t) if now.duration_since(t) <= st.double_tap => Self::begin(st, Kind::Tap),
            _ => {
                st.last_tap = Some(now);
                None
            }
        }
    }
}
