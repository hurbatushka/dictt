//! Live typing: types recognized text into the focused field while the user speaks.
//! Keeps what was already typed; on every update erases only the changed tail
//! (backspaces) and types the new one, like Telegram's dictation fixing commas.
//! Typing goes through synthetic Unicode key events, the clipboard is never touched.
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

enum Msg {
    Target(String),
    Finish(String),
    Cancel,
}

pub struct LiveTyper {
    tx: Sender<Msg>,
    handle: JoinHandle<Result<(), String>>,
}

#[derive(Clone)]
pub struct LiveSink(Sender<Msg>);

impl LiveSink {
    /// The full text recognized so far (dictionary already applied).
    pub fn set(&self, text: String) {
        let _ = self.0.send(Msg::Target(text));
    }
}

impl LiveTyper {
    pub fn start() -> Option<LiveTyper> {
        let (tx, rx) = mpsc::channel();
        let handle = std::thread::Builder::new()
            .name("dictt-live".into())
            .spawn(move || run(rx))
            .ok()?;
        Some(LiveTyper { tx, handle })
    }

    pub fn sink(&self) -> LiveSink {
        LiveSink(self.tx.clone())
    }

    /// Brings the field to exactly `text` and stops.
    pub fn finish(self, text: String) -> Result<(), String> {
        let _ = self.tx.send(Msg::Finish(text));
        self.handle
            .join()
            .unwrap_or_else(|_| Err("live typer crashed".into()))
    }

    /// Erases everything typed during this dictation.
    pub fn cancel(self) {
        let _ = self.tx.send(Msg::Cancel);
        let _ = self.handle.join();
    }
}

fn run(rx: Receiver<Msg>) -> Result<(), String> {
    let mut typed: Vec<char> = Vec::new();
    while let Ok(first) = rx.recv() {
        // coalesce: only the newest target matters, stop/cancel win
        let mut msg = first;
        while let Ok(next) = rx.try_recv() {
            let terminal = !matches!(msg, Msg::Target(_));
            if terminal {
                break;
            }
            msg = next;
        }
        match msg {
            Msg::Target(t) => {
                if let Err(e) = sync(&mut typed, &t) {
                    log::warn!("live typing: {e}");
                }
            }
            Msg::Finish(t) => return sync(&mut typed, &t),
            Msg::Cancel => return sync(&mut typed, ""),
        }
    }
    Ok(())
}

/// Number of leading chars `a` and `b` share.
pub fn common_prefix(a: &[char], b: &[char]) -> usize {
    a.iter().zip(b).take_while(|(x, y)| x == y).count()
}

fn sync(typed: &mut Vec<char>, target: &str) -> Result<(), String> {
    let want: Vec<char> = target.chars().collect();
    let keep = common_prefix(typed, &want);
    let erase = typed.len() - keep;
    if erase > 0 {
        backspace(erase)?;
        typed.truncate(keep);
    }
    if keep < want.len() {
        let add: String = want[keep..].iter().collect();
        type_text(&add)?;
        typed.extend_from_slice(&want[keep..]);
    }
    Ok(())
}

#[cfg(target_os = "macos")]
mod os {
    use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    use std::time::Duration;

    const KEY_DELETE: u16 = 51;

    fn source() -> Result<CGEventSource, String> {
        // Private state: the held hotkey modifier (e.g. Option) must not leak into typed keys
        CGEventSource::new(CGEventSourceStateID::Private).map_err(|_| "event source".to_string())
    }

    fn post(src: &CGEventSource, key: u16, text: Option<&str>) -> Result<(), String> {
        for down in [true, false] {
            let ev = CGEvent::new_keyboard_event(src.clone(), key, down)
                .map_err(|_| "keyboard event")?;
            ev.set_flags(CGEventFlags::empty());
            if let Some(t) = text {
                ev.set_string(t);
            }
            ev.post(CGEventTapLocation::HID);
        }
        std::thread::sleep(Duration::from_millis(2));
        Ok(())
    }

    pub fn backspace(n: usize) -> Result<(), String> {
        let src = source()?;
        for _ in 0..n {
            post(&src, KEY_DELETE, None)?;
        }
        Ok(())
    }

    pub fn type_text(text: &str) -> Result<(), String> {
        let src = source()?;
        // one event carries at most ~20 UTF-16 units; send small chunks
        let chars: Vec<char> = text.chars().collect();
        for chunk in chars.chunks(8) {
            let s: String = chunk.iter().collect();
            post(&src, 0, Some(&s))?;
        }
        Ok(())
    }
}

#[cfg(target_os = "windows")]
mod os {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};

    fn enigo() -> Result<Enigo, String> {
        Enigo::new(&Settings::default()).map_err(|e| e.to_string())
    }

    pub fn backspace(n: usize) -> Result<(), String> {
        let mut e = enigo()?;
        for _ in 0..n {
            e.key(Key::Backspace, Direction::Click)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn type_text(text: &str) -> Result<(), String> {
        enigo()?.text(text).map_err(|e| e.to_string())
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod os {
    pub fn backspace(_n: usize) -> Result<(), String> {
        Err("not supported".into())
    }
    pub fn type_text(_t: &str) -> Result<(), String> {
        Err("not supported".into())
    }
}

use os::{backspace, type_text};

#[cfg(test)]
mod tests {
    use super::common_prefix;

    #[test]
    fn prefix_counts_chars() {
        let a: Vec<char> = "привет мир".chars().collect();
        let b: Vec<char> = "привет, мир".chars().collect();
        assert_eq!(common_prefix(&a, &b), 6);
    }
}
