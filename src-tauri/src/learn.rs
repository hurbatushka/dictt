//! Learning from corrections: after dictt pastes text, it watches the focused field for a while.
//! If the user fixes one to three words of what was inserted (ёдеск → Yodesk), the indicator
//! offers to add the pair to the dictionary. macOS only for now (Accessibility API).
use serde::Serialize;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::AppHandle;

/// Bumped by every new dictation: a running watcher then stops.
static GEN: AtomicU64 = AtomicU64::new(0);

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

/// The replaced words when `b` is `a` with one to three words changed.
fn word_change(a: &str, b: &str) -> Option<Suggestion> {
    let wa: Vec<&str> = a.split_whitespace().map(clean).filter(|w| !w.is_empty()).collect();
    let wb: Vec<&str> = b.split_whitespace().map(clean).filter(|w| !w.is_empty()).collect();
    let p = wa.iter().zip(&wb).take_while(|(x, y)| x == y).count();
    let max_s = wa.len().min(wb.len()) - p;
    let s = wa.iter().rev().zip(wb.iter().rev()).take(max_s).take_while(|(x, y)| x == y).count();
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
    Some(Suggestion { from: from.to_lowercase(), to })
}

/// The correction inside `after`, if the inserted text in `before` was edited in place.
pub fn find_edit(inserted: &str, before: &str, after: &str) -> Option<Suggestion> {
    let i = before.rfind(inserted)?;
    let (prefix, suffix) = (&before[..i], &before[i + inserted.len()..]);
    if !after.starts_with(prefix) || !after.ends_with(suffix) || after.len() < prefix.len() + suffix.len() {
        return None;
    }
    word_change(inserted, &after[prefix.len()..after.len() - suffix.len()])
}

#[cfg(target_os = "macos")]
mod ax {
    use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
    use core_foundation::string::{CFString, CFStringRef};
    use std::ffi::c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    unsafe extern "C" {
        fn AXUIElementCreateSystemWide() -> *const c_void;
        fn AXUIElementCopyAttributeValue(el: *const c_void, attr: CFStringRef, value: *mut CFTypeRef) -> i32;
        fn CFEqual(a: CFTypeRef, b: CFTypeRef) -> bool;
        fn CFGetTypeID(cf: CFTypeRef) -> usize;
        fn CFStringGetTypeID() -> usize;
    }

    /// An owned AXUIElement.
    pub struct Element(CFTypeRef);
    unsafe impl Send for Element {}
    impl Drop for Element {
        fn drop(&mut self) {
            unsafe { CFRelease(self.0) };
        }
    }
    impl PartialEq for Element {
        fn eq(&self, o: &Self) -> bool {
            unsafe { CFEqual(self.0, o.0) }
        }
    }

    fn attr(el: *const c_void, name: &str) -> Option<CFTypeRef> {
        let key = CFString::new(name);
        let mut v: CFTypeRef = std::ptr::null();
        // SAFETY: el is a live AXUIElement; v receives a +1 reference on success.
        let err = unsafe { AXUIElementCopyAttributeValue(el, key.as_concrete_TypeRef(), &mut v) };
        (err == 0 && !v.is_null()).then_some(v)
    }

    pub fn focused() -> Option<Element> {
        // SAFETY: plain Accessibility calls; every +1 reference is released.
        unsafe {
            let sys = AXUIElementCreateSystemWide();
            let el = attr(sys, "AXFocusedUIElement");
            CFRelease(sys);
            el.map(Element)
        }
    }

    pub fn value(el: &Element) -> Option<String> {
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

/// Watches the focused field after an insertion and offers a dictionary entry for a correction.
#[cfg(target_os = "macos")]
pub fn watch(app: &AppHandle, inserted: String) {
    use std::time::{Duration, Instant};
    let generation = GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let app = app.clone();
    let _ = std::thread::Builder::new().name("dictt-learn".into()).spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        let Some(el) = ax::focused() else { return };
        let Some(before) = ax::value(&el) else { return };
        // a big document (code editor, long note) would be read again every 0.6 s: skip it
        if before.len() > 20_000 || !before.contains(&inserted) {
            return;
        }
        let started = Instant::now();
        let (mut last, mut changed_at) = (before.clone(), Instant::now());
        while started.elapsed() < Duration::from_secs(45) {
            std::thread::sleep(Duration::from_millis(600));
            if GEN.load(Ordering::Relaxed) != generation {
                return;
            }
            let left = ax::focused().is_none_or(|f| f != el);
            if !left && let Some(v) = ax::value(&el) && v != last {
                last = v;
                changed_at = Instant::now();
                continue;
            }
            // the user stopped typing for a moment, or moved on to another field
            let settled = left || changed_at.elapsed() > Duration::from_millis(2500);
            if settled && last != before {
                if let Some(s) = find_edit(&inserted, &before, &last) {
                    offer(&app, s);
                }
                return;
            }
            if left {
                return;
            }
        }
    });
}

#[cfg(not(target_os = "macos"))]
pub fn watch(_app: &AppHandle, _inserted: String) {}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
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
        Some(Suggestion { from: from.into(), to: to.into() })
    }

    #[test]
    fn word_fixed_in_place() {
        let ins = "Открой ёдеск и создай задачу.";
        assert_eq!(
            find_edit(ins, &format!("Привет. {ins} Ок"), "Привет. Открой Yodesk и создай задачу. Ок"),
            s("ёдеск", "Yodesk")
        );
    }

    #[test]
    fn two_words_into_one() {
        assert_eq!(find_edit("зайди в джи хаб", "зайди в джи хаб", "зайди в GitHub"), s("джи хаб", "GitHub"));
    }

    #[test]
    fn ignores_rewrites_and_case() {
        assert_eq!(find_edit("привет как дела у тебя", "привет как дела у тебя", "совсем другой текст тут вот"), None);
        assert_eq!(find_edit("привет мир", "привет мир", "Привет мир"), None);
        assert_eq!(find_edit("abc", "abc", "zzz abc"), None);
    }
}
