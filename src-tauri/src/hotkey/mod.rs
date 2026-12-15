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

impl State {
    fn configure(&mut self, s: &Settings) {
        let mods = families(&s.hotkey.mods);
        let changed = self.code != s.hotkey.code || self.mods != mods || self.mode != s.mode;
        self.code = s.hotkey.code;
        self.mods = mods;
        self.mode = s.mode;
        self.double_tap = Duration::from_millis(s.double_tap_ms as u64);
        self.esc_cancels = s.esc_cancels;
        // Saving microphone/appearance settings must not lose the pending key-up.
        if changed {
            self.down = false;
            self.last_tap = None;
            self.generation += 1;
        }
    }

    /// A key of the hotkey. A single key matches exactly (right Option is not left Option);
    /// in a combination either side of a modifier counts.
    fn part_of(&self, code: u32) -> bool {
        if self.mods.is_empty() {
            code == self.code
        } else {
            family(code) == family(self.code) || self.mods.contains(&family(code))
        }
    }

    /// Which key going down can start the hotkey. When every key of a combination is a modifier
    /// (⌃ + ⌥), the order they are pressed in does not matter; otherwise the main key comes last.
    fn triggered_by(&self, code: u32) -> bool {
        if self.mods.is_empty() || !is_modifier(self.code) {
            code == self.code || (!self.mods.is_empty() && family(code) == family(self.code))
        } else {
            self.part_of(code)
        }
    }

    fn all_held(&self) -> bool {
        let fams: HashSet<u32> = self.pressed.iter().map(|c| family(*c)).collect();
        let main = if self.mods.is_empty() {
            self.pressed.contains(&self.code)
        } else {
            fams.contains(&family(self.code))
        };
        main && self.mods.iter().all(|m| fams.contains(m))
    }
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

/// Only shortcut keys need the Windows state-query fallback. Capture is handled
/// by the hook or settings window, so assigning a key cannot start a recording.
#[cfg(target_os = "windows")]
pub(crate) fn poll_keys() -> Vec<u32> {
    let Some(hub) = HUB.get() else { return vec![] };
    let Ok(st) = hub.st.try_lock() else {
        return vec![];
    };
    if st.capture.is_some() {
        return vec![];
    }
    let mut keys = vec![st.code];
    if !st.mods.is_empty() {
        keys.extend(&st.mods);
        // Either side of a modifier is valid in a combination.
        for code in keys.clone() {
            match family(code) {
                0xA0 | 0xA2 | 0xA4 => keys.extend([family(code), family(code) + 1]),
                0x5B => keys.extend([0x5B, 0x5C]),
                _ => (),
            }
        }
    }
    if st.active && st.esc_cancels {
        keys.push(ESC);
    }
    keys.sort_unstable();
    keys.dedup();
    keys
}

pub fn start(settings: &Settings, out: impl Fn(Action) + Send + Sync + 'static) {
    log::info!(
        "hotkey configured: code {} ({}), modifiers {:?}, mode {:?}",
        settings.hotkey.code,
        settings.hotkey.label,
        settings.hotkey.mods,
        settings.mode
    );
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
        st.configure(s);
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
    let r = match rx.recv_timeout(timeout) {
        Ok(h) => {
            log::info!("hotkey capture: got code {} ({})", h.code, h.label);
            Ok(h)
        }
        Err(mpsc::RecvTimeoutError::Timeout) => {
            log::warn!("hotkey capture: timed out without a key from the system hook");
            Err("Время вышло".to_string())
        }
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            log::info!("hotkey capture: cancelled by window");
            Err("Захват отменён".to_string())
        }
    };
    if let Ok(mut st) = hub.st.lock() {
        st.capture = None;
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

fn is_modifier(code: u32) -> bool {
    platform::is_modifier(code)
}

fn families(codes: &[u32]) -> Vec<u32> {
    codes.iter().map(|c| family(*c)).collect()
}

/// A hotkey from keys pressed together: the last one is the main key, the rest are held with it.
pub fn from_codes(codes: &[u32]) -> Hotkey {
    let (code, mods) = codes
        .split_last()
        .map(|(c, m)| (*c, m.to_vec()))
        .unwrap_or((0, vec![]));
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
            if code == ESC && down && st.esc_cancels && st.active && st.code != ESC {
                Some(Action::Cancel)
            } else if down && st.triggered_by(code) {
                if st.down || !st.all_held() {
                    None
                } else {
                    st.down = true;
                    self.on_down(&mut st)
                }
            } else if !down && st.down && st.part_of(code) {
                // releasing the main key or any key of the combination ends the press
                st.down = false;
                Self::on_up(&mut st)
            } else {
                None
            }
        };
        if let Some(a) = action {
            log::info!("hotkey action: {a:?}");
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
                        log::info!("hotkey action: {a:?}");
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

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    const KEYS: [u32; 7] = [54, 55, 56, 58, 59, 61, 2];
    #[cfg(target_os = "windows")]
    const KEYS: [u32; 7] = [0x5C, 0x5B, 0xA0, 0xA4, 0xA2, 0xA5, 0x44];
    const RCMD: u32 = KEYS[0];
    const LCMD: u32 = KEYS[1];
    const LSHIFT: u32 = KEYS[2];
    const LOPT: u32 = KEYS[3];
    const LCTRL: u32 = KEYS[4];
    const ROPT: u32 = KEYS[5];
    const D: u32 = KEYS[6];

    fn hub(code: u32, mods: &[u32]) -> (Arc<Hub>, Arc<Mutex<Vec<Action>>>) {
        let log: Arc<Mutex<Vec<Action>>> = Default::default();
        let l = log.clone();
        let hub = Arc::new(Hub {
            st: Mutex::new(State {
                code,
                mode: Mode::Hold,
                double_tap: Duration::from_millis(350),
                esc_cancels: true,
                down: false,
                down_at: Instant::now(),
                generation: 0,
                last_tap: None,
                active: false,
                kind: Kind::None,
                swallow_up: false,
                capture: None,
                mods: families(mods),
                pressed: HashSet::new(),
                captured: Vec::new(),
            }),
            out: Box::new(move |a| l.lock().unwrap().push(a)),
        });
        (hub, log)
    }

    fn press(h: &Arc<Hub>, keys: &[(u32, bool)]) {
        for (c, d) in keys {
            h.key_event(*c, *d);
            if *d {
                // hold mode ignores presses shorter than 200 ms
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    }

    fn held_long(h: &Arc<Hub>) {
        h.st.lock().unwrap().down_at = Instant::now() - Duration::from_millis(400);
    }

    #[test]
    fn single_key_is_exact() {
        let (h, log) = hub(ROPT, &[]);
        press(&h, &[(LOPT, true), (LOPT, false)]);
        assert!(
            log.lock().unwrap().is_empty(),
            "left Option must not trigger right Option"
        );
        press(&h, &[(ROPT, true)]);
        held_long(&h);
        press(&h, &[(ROPT, false)]);
        assert_eq!(*log.lock().unwrap(), vec![Action::Start, Action::Stop]);
    }

    #[test]
    fn combo_needs_all_keys_and_either_side() {
        let (h, log) = hub(D, &[LCMD, LSHIFT]);
        press(&h, &[(D, true), (D, false)]);
        press(&h, &[(LCMD, true), (D, true), (D, false), (LCMD, false)]);
        assert!(
            log.lock().unwrap().is_empty(),
            "D alone or ⌘D must not trigger ⌘⇧D"
        );
        press(&h, &[(RCMD, true), (LSHIFT, true), (D, true)]);
        assert_eq!(*log.lock().unwrap(), vec![Action::Start]);
        held_long(&h);
        // releasing a modifier ends the press
        press(&h, &[(LSHIFT, false)]);
        assert_eq!(*log.lock().unwrap(), vec![Action::Start, Action::Stop]);
        press(&h, &[(D, false), (RCMD, false)]);
        assert_eq!(log.lock().unwrap().len(), 2);
    }

    #[test]
    fn modifier_only_combo_in_any_order() {
        let (h, log) = hub(LOPT, &[LCTRL]);
        press(&h, &[(LOPT, true), (LCTRL, true)]);
        assert_eq!(*log.lock().unwrap(), vec![Action::Start]);
        held_long(&h);
        press(&h, &[(LOPT, false), (LCTRL, false)]);
        assert_eq!(*log.lock().unwrap(), vec![Action::Start, Action::Stop]);
    }

    #[test]
    fn letter_combo_main_key_must_be_last() {
        let (h, log) = hub(D, &[LCMD]);
        press(&h, &[(D, true), (LCMD, true)]);
        assert!(log.lock().unwrap().is_empty());
    }

    #[test]
    fn capture_takes_keys_until_first_release() {
        let (h, _) = hub(ROPT, &[]);
        let (tx, rx) = mpsc::channel();
        h.st.lock().unwrap().capture = Some(tx);
        press(&h, &[(LCMD, true), (LSHIFT, true), (D, true), (D, false)]);
        let k = rx.try_recv().unwrap();
        assert_eq!((k.code, k.mods.clone()), (D, vec![LCMD, LSHIFT]));
        assert_eq!(
            k.label,
            if cfg!(target_os = "windows") {
                "Win + Shift + D"
            } else {
                "⌘ + ⇧ + D"
            }
        );
        // the rest of the release does not start anything
        press(&h, &[(LSHIFT, false), (LCMD, false)]);
    }

    #[test]
    fn capture_single_key() {
        let (h, _) = hub(ROPT, &[]);
        let (tx, rx) = mpsc::channel();
        h.st.lock().unwrap().capture = Some(tx);
        press(&h, &[(ROPT, true), (ROPT, false)]);
        let k = rx.try_recv().unwrap();
        let expected = if cfg!(target_os = "windows") {
            "Правый Alt"
        } else {
            "Правый ⌥ Option"
        };
        assert_eq!(
            (k.code, k.mods.len(), k.label.as_str()),
            (ROPT, 0, expected)
        );
    }

    #[test]
    fn old_settings_without_new_fields_load() {
        let json = r#"{"hotkey":{"code":61,"label":"Правый ⌥ Option"},"mode":"both","indicator":{"look":"bars"}}"#;
        let s: Settings = serde_json::from_str(json).expect("parses");
        assert!(s.hotkey.mods.is_empty());
        assert!(s.microphone.is_empty());
        assert!(s.learn);
        assert_eq!(s.indicator.edge, "aura");
    }

    #[test]
    fn microphone_change_keeps_held_shortcut_release() {
        let (h, actions) = hub(ROPT, &[]);
        press(&h, &[(ROPT, true)]);
        held_long(&h);
        let settings = Settings {
            hotkey: from_codes(&[ROPT]),
            mode: Mode::Hold,
            microphone: "selected-device".into(),
            ..Settings::default()
        };
        h.st.lock().unwrap().configure(&settings);
        press(&h, &[(ROPT, false)]);
        assert_eq!(*actions.lock().unwrap(), vec![Action::Start, Action::Stop]);
    }
}
