//! Learning from corrections: after dictt inserts text, it watches the focused field for a while.
//! If the user fixes one to three words of what was inserted (ёдеск → Yodesk), the indicator
//! offers to add the pair to the dictionary. The field is read through the Accessibility API on
//! macOS and UI Automation on Windows.
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::AppHandle;

/// Bumped by every new dictation: a running watcher then stops.
static GEN: AtomicU64 = AtomicU64::new(0);

/// How long the inserted text may take to show up in the field: paste and live typing land
/// asynchronously, and Chromium/Electron build their accessibility tree on the first request.
const APPEAR: Duration = Duration::from_secs(3);
/// How long the field is watched for a correction.
const WATCH: Duration = Duration::from_secs(45);
/// A pause in typing this long means the correction is finished.
const SETTLE: Duration = Duration::from_millis(2500);
const POLL: Duration = Duration::from_millis(200);
/// A big document (code editor, long note) would be read again on every poll: skip it.
const MAX_FIELD: usize = 20_000;

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Suggestion {
    pub from: String,
    pub to: String,
}

pub fn cancel() {
    GEN.fetch_add(1, Ordering::Relaxed);
}

fn clean(w: &str) -> &str {
    w.trim_matches(|c: char| !c.is_alphanumeric())
}

/// Field text as apps report it differs in small ways from what was typed: web editors turn
/// spaces into no-break spaces, Windows controls use CRLF, some insert zero-width marks.
fn norm(s: &str) -> String {
    s.replace("\r\n", "\n")
        .chars()
        .filter(|c| !matches!(c, '\u{200b}' | '\u{feff}'))
        .map(|c| match c {
            '\r' => '\n',
            '\u{a0}' | '\u{202f}' => ' ',
            c => c,
        })
        .collect()
}

/// The replaced words when `b` is `a` with one to three words changed.
fn word_change(a: &str, b: &str) -> Option<Suggestion> {
    let wa: Vec<&str> = a
        .split_whitespace()
        .map(clean)
        .filter(|w| !w.is_empty())
        .collect();
    let wb: Vec<&str> = b
        .split_whitespace()
        .map(clean)
        .filter(|w| !w.is_empty())
        .collect();
    let p = wa.iter().zip(&wb).take_while(|(x, y)| x == y).count();
    let max_s = wa.len().min(wb.len()) - p;
    let s = wa
        .iter()
        .rev()
        .zip(wb.iter().rev())
        .take(max_s)
        .take_while(|(x, y)| x == y)
        .count();
    let (ma, mb) = (&wa[p..wa.len() - s], &wb[p..wb.len() - s]);
    if !(1..=3).contains(&ma.len()) || !(1..=3).contains(&mb.len()) {
        return None;
    }
    // a rewrite of the whole phrase is not a correction of a term
    if p + s == 0 && wa.len() > 3 {
        return None;
    }
    let (from, to) = (ma.join(" "), mb.join(" "));
    // only the first letter's case: the user fixed the sentence, not the word
    if from.to_lowercase() == to.to_lowercase() && from.chars().skip(1).eq(to.chars().skip(1)) {
        return None;
    }
    Some(Suggestion {
        from: from.to_lowercase(),
        to,
    })
}

/// The correction inside `after`, if the inserted text in `before` was edited in place.
pub fn find_edit(inserted: &str, before: &str, after: &str) -> Option<Suggestion> {
    let i = before.rfind(inserted)?;
    let (prefix, suffix) = (&before[..i], &before[i + inserted.len()..]);
    if !after.starts_with(prefix)
        || !after.ends_with(suffix)
        || after.len() < prefix.len() + suffix.len()
    {
        return None;
    }
    word_change(inserted, &after[prefix.len()..after.len() - suffix.len()])
}

/// Follows the field's text and remembers the latest correction seen. A chat clears the field
/// right after the fix when the message is sent, so the last correction is kept, not only the
/// text at the end.
struct Tracker {
    inserted: String,
    before: String,
    last: String,
    changed_at: Instant,
    best: Option<Suggestion>,
}

impl Tracker {
    fn new(inserted: String, before: String) -> Self {
        Tracker {
            inserted,
            last: before.clone(),
            before,
            changed_at: Instant::now(),
            best: None,
        }
    }

    /// Takes a new reading of the field.
    fn see(&mut self, v: String) {
        if v == self.last {
            return;
        }
        if v == self.before {
            // the user put the text back as it was
            self.best = None;
        } else if let Some(s) = find_edit(&self.inserted, &self.before, &v) {
            self.best = Some(s);
        }
        self.last = v;
        self.changed_at = Instant::now();
    }

    /// The user edited the field and then paused.
    fn settled(&self) -> bool {
        self.last != self.before && self.changed_at.elapsed() > SETTLE
    }
}

#[cfg(target_os = "macos")]
mod field {
    use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
    use core_foundation::boolean::CFBoolean;
    use core_foundation::string::{CFString, CFStringRef};
    use std::ffi::c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXUIElementCreateSystemWide() -> *const c_void;
        fn AXUIElementCopyAttributeValue(
            el: *const c_void,
            attr: CFStringRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXUIElementSetAttributeValue(
            el: *const c_void,
            attr: CFStringRef,
            value: CFTypeRef,
        ) -> i32;
        fn AXUIElementSetMessagingTimeout(el: *const c_void, seconds: f32) -> i32;
        fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> bool;
        fn CFGetTypeID(cf: CFTypeRef) -> usize;
        fn CFStringGetTypeID() -> usize;
    }

    /// An owned AXUIElement.
    pub struct Field(CFTypeRef);
    impl Drop for Field {
        fn drop(&mut self) {
            unsafe { CFRelease(self.0) };
        }
    }

    fn attr(el: *const c_void, name: &str) -> Option<CFTypeRef> {
        let key = CFString::new(name);
        let mut v: CFTypeRef = std::ptr::null();
        // SAFETY: el is a live AXUIElement; v receives a +1 reference on success.
        let err = unsafe { AXUIElementCopyAttributeValue(el, key.as_concrete_TypeRef(), &mut v) };
        (err == 0 && !v.is_null()).then_some(v)
    }

    pub struct Reader;

    impl Reader {
        /// Chrome and Electron apps (Slack, VS Code, Claude…) expose their text fields only after
        /// an assistive app asks for it: this is the switch they listen to, as VoiceOver does.
        pub fn new() -> Option<Self> {
            // SAFETY: plain Accessibility calls; every +1 reference is released.
            unsafe {
                let sys = AXUIElementCreateSystemWide();
                if let Some(app) = attr(sys, "AXFocusedApplication") {
                    let key = CFString::new("AXManualAccessibility");
                    let yes = CFBoolean::true_value();
                    AXUIElementSetAttributeValue(
                        app,
                        key.as_concrete_TypeRef(),
                        yes.as_CFTypeRef(),
                    );
                    CFRelease(app);
                }
                CFRelease(sys);
            }
            Some(Reader)
        }

        pub fn focused(&self) -> Option<Field> {
            // SAFETY: plain Accessibility calls; every +1 reference is released.
            unsafe {
                let sys = AXUIElementCreateSystemWide();
                let el = attr(sys, "AXFocusedUIElement");
                CFRelease(sys);
                el.map(Field)
            }
        }

        /// The selected text of a field; a hung app answers within a short timeout or not at all.
        pub fn selected(&self, el: &Field) -> Option<String> {
            // SAFETY: el is a live AXUIElement; v is a +1 CFTypeRef, wrapped only when a string.
            unsafe {
                AXUIElementSetMessagingTimeout(el.0, 0.3);
                let v = attr(el.0, "AXSelectedText")?;
                if CFGetTypeID(v) != CFStringGetTypeID() {
                    CFRelease(v);
                    return None;
                }
                Some(CFString::wrap_under_create_rule(v as CFStringRef).to_string())
            }
        }

        pub fn same(&self, a: &Field, b: &Field) -> bool {
            unsafe { CFEqual(a.0, b.0) }
        }

        pub fn value(&self, el: &Field) -> Option<String> {
            let v = attr(el.0, "AXValue")?;
            // SAFETY: v is a +1 CFTypeRef; wrapped as CFString only when it is one.
            unsafe {
                if CFGetTypeID(v) != CFStringGetTypeID() {
                    CFRelease(v);
                    return None;
                }
                Some(CFString::wrap_under_create_rule(v as CFStringRef).to_string())
            }
        }
    }
}

#[cfg(target_os = "windows")]
mod field {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        CoUninitialize,
    };
    use windows::Win32::UI::Accessibility::{
        CUIAutomation, IUIAutomation, IUIAutomationElement, IUIAutomationTextPattern,
        IUIAutomationValuePattern, UIA_TextPatternId, UIA_ValuePatternId,
    };

    pub struct Field(IUIAutomationElement);

    /// UI Automation client for the watcher thread. COM stays initialized while it lives.
    pub struct Reader {
        uia: Option<IUIAutomation>,
        com: bool,
    }

    impl Drop for Reader {
        fn drop(&mut self) {
            self.uia = None;
            if self.com {
                unsafe { CoUninitialize() };
            }
        }
    }

    impl Reader {
        pub fn new() -> Option<Self> {
            // SAFETY: COM is initialized on this thread before the automation object is made,
            // and uninitialized in Drop after it is released.
            unsafe {
                let com = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
                let uia = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok();
                let r = Reader { uia, com };
                r.uia.is_some().then_some(r)
            }
        }

        fn uia(&self) -> &IUIAutomation {
            self.uia.as_ref().expect("made in new")
        }

        pub fn focused(&self) -> Option<Field> {
            unsafe { self.uia().GetFocusedElement() }.ok().map(Field)
        }

        pub fn same(&self, a: &Field, b: &Field) -> bool {
            unsafe { self.uia().CompareElements(&a.0, &b.0) }.is_ok_and(|r| r.as_bool())
        }

        /// The text of an edit box (Value pattern) or a rich editor (Text pattern).
        pub fn value(&self, f: &Field) -> Option<String> {
            // SAFETY: COM calls on live interfaces owned by this thread.
            unsafe {
                if f.0.CurrentIsPassword().is_ok_and(|p| p.as_bool()) {
                    return None;
                }
                if let Ok(p) =
                    f.0.GetCurrentPatternAs::<IUIAutomationValuePattern>(UIA_ValuePatternId)
                    && let Ok(v) = p.CurrentValue()
                    && !v.is_empty()
                {
                    return Some(v.to_string());
                }
                let p =
                    f.0.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
                        .ok()?;
                let text = p
                    .DocumentRange()
                    .ok()?
                    .GetText(super::MAX_FIELD as i32 + 1)
                    .ok()?;
                Some(text.to_string())
            }
        }

        /// The selected text (Text pattern); edit boxes without it give nothing.
        pub fn selected(&self, f: &Field) -> Option<String> {
            // SAFETY: COM calls on live interfaces owned by this thread.
            unsafe {
                if f.0.CurrentIsPassword().is_ok_and(|p| p.as_bool()) {
                    return None;
                }
                let p =
                    f.0.GetCurrentPatternAs::<IUIAutomationTextPattern>(UIA_TextPatternId)
                        .ok()?;
                let ranges = p.GetSelection().ok()?;
                let mut out = String::new();
                for i in 0..ranges.Length().ok()? {
                    out += &ranges
                        .GetElement(i)
                        .ok()?
                        .GetText(super::MAX_FIELD as i32 + 1)
                        .ok()?
                        .to_string();
                }
                Some(out)
            }
        }
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod field {
    pub struct Field;
    pub struct Reader;
    impl Reader {
        pub fn new() -> Option<Self> {
            None
        }
        pub fn focused(&self) -> Option<Field> {
            None
        }
        pub fn same(&self, _a: &Field, _b: &Field) -> bool {
            false
        }
        pub fn value(&self, _f: &Field) -> Option<String> {
            None
        }
        pub fn selected(&self, _f: &Field) -> Option<String> {
            None
        }
    }
}

/// The text selected in the focused field, if any: what «правка выделенного» changes.
/// Runs on its own thread so a hung app can't hold dictation up for more than a moment.
pub fn selection() -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let text = field::Reader::new().and_then(|r| {
            let f = r.focused()?;
            r.selected(&f)
        });
        let _ = tx.send(text);
    });
    let text = rx.recv_timeout(Duration::from_millis(400)).ok().flatten()?;
    (!text.trim().is_empty() && text.chars().count() <= MAX_FIELD).then_some(text)
}

/// Watches the focused field after an insertion and offers a dictionary entry for a correction.
pub fn watch(app: &AppHandle, inserted: String) {
    let generation = GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let live = move || GEN.load(Ordering::Relaxed) == generation;
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("dictt-learn".into())
        .spawn(move || {
            let Some(r) = field::Reader::new() else {
                return;
            };
            let inserted = norm(inserted.trim());
            let read = |f: &field::Field| r.value(f).map(|v| norm(&v));

            // wait until the field shows what was inserted
            let shown = Instant::now();
            let (el, before) = loop {
                std::thread::sleep(POLL);
                if !live() {
                    return;
                }
                if let Some(el) = r.focused()
                    && let Some(v) = read(&el)
                    && v.contains(&inserted)
                {
                    break (el, v);
                }
                if shown.elapsed() > APPEAR {
                    log::info!("learn: the field's text cannot be read here");
                    return;
                }
            };
            if before.len() > MAX_FIELD {
                log::info!("learn: the field is too big to follow");
                return;
            }

            let mut t = Tracker::new(inserted, before);
            let started = Instant::now();
            while started.elapsed() < WATCH && !t.settled() {
                std::thread::sleep(POLL);
                if !live() {
                    return;
                }
                // the user moved on to another field or window
                let Some(v) = r
                    .focused()
                    .filter(|f| r.same(f, &el))
                    .and_then(|_| read(&el))
                else {
                    break;
                };
                t.see(v);
            }
            match t.best {
                Some(s) => offer(&app, s),
                None if t.last != t.before => {
                    log::info!("learn: the edit is not a word correction")
                }
                None => {}
            }
        });
}

fn offer(app: &AppHandle, s: Suggestion) {
    use tauri::Emitter;
    let known = crate::settings::current(app)
        .dictionary
        .iter()
        .any(|d| d.from.to_lowercase() == s.from);
    if known {
        return;
    }
    log::info!("learn: offering a dictionary entry");
    crate::hud::show_suggestion(app);
    let _ = app.emit("dictionary://suggest", s);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(from: &str, to: &str) -> Option<Suggestion> {
        Some(Suggestion {
            from: from.into(),
            to: to.into(),
        })
    }

    #[test]
    fn word_fixed_in_place() {
        let ins = "Открой ёдеск и создай задачу.";
        assert_eq!(
            find_edit(
                ins,
                &format!("Привет. {ins} Ок"),
                "Привет. Открой Yodesk и создай задачу. Ок"
            ),
            s("ёдеск", "Yodesk")
        );
    }

    #[test]
    fn two_words_into_one() {
        assert_eq!(
            find_edit("зайди в джи хаб", "зайди в джи хаб", "зайди в GitHub"),
            s("джи хаб", "GitHub")
        );
    }

    #[test]
    fn ignores_rewrites_and_case() {
        assert_eq!(
            find_edit(
                "привет как дела у тебя",
                "привет как дела у тебя",
                "совсем другой текст тут вот"
            ),
            None
        );
        assert_eq!(find_edit("привет мир", "привет мир", "Привет мир"), None);
        assert_eq!(find_edit("abc", "abc", "zzz abc"), None);
    }

    #[test]
    fn web_and_windows_spacing() {
        let field = norm("Привет.\r\nОткрой\u{a0}ёдеск и\u{200b} создай задачу.");
        assert!(field.contains(&norm("Открой ёдеск и создай задачу.")));
    }

    #[test]
    fn keeps_the_fix_after_the_message_is_sent() {
        let ins = "открой ёдеск и создай задачу";
        let mut t = Tracker::new(ins.into(), ins.into());
        t.see("открой  и создай задачу".into());
        t.see("открой Yodesk и создай задачу".into());
        t.see(String::new());
        assert_eq!(t.best, s("ёдеск", "Yodesk"));
    }

    #[test]
    fn undoing_the_fix_drops_it() {
        let ins = "открой ёдеск и создай задачу";
        let mut t = Tracker::new(ins.into(), ins.into());
        t.see("открой Yodesk и создай задачу".into());
        t.see(ins.into());
        assert_eq!(t.best, None);
    }

    #[test]
    fn typing_on_after_the_fix_keeps_it() {
        let ins = "открой ёдеск и создай задачу.";
        let mut t = Tracker::new(ins.into(), ins.into());
        t.see("открой Yodesk и создай задачу.".into());
        t.see("открой Yodesk и создай задачу. А потом ещё одну и ещё".into());
        assert_eq!(t.best, s("ёдеск", "Yodesk"));
    }
}
