//! What the subtitle overlay shows, without threads or UI: phrases are split into short sentences,
//! translated one by one (a cache keeps unchanged ones), and the last lines are kept.
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// A sentence longer than this is cut into pieces: long inputs translate slowly and fill the screen.
const MAX_WORDS: usize = 18;
/// Lines the overlay shows.
pub const SHOWN: usize = 2;
/// The unfinished phrase is translated again after it grew by this many words...
const LIVE_WORDS: usize = 2;
/// ...or after this time with any change.
const LIVE_EVERY: Duration = Duration::from_millis(600);
/// A lone first word is often cut ("Hell" for "Hello"): its translation would only flicker.
const LIVE_MIN_WORDS: usize = 2;

pub trait Translate {
    fn translate(&mut self, text: &str) -> String;
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Line {
    /// what was said
    pub original: String,
    /// the translation (the same text when the language already is the target one)
    pub text: String,
    /// the spoken language ("es")
    pub lang: String,
    /// still being spoken: the text can change
    pub live: bool,
}

/// Splits recognized text into sentences, and long sentences into pieces of at most `MAX_WORDS`
/// words (after a comma when there is one), so earlier pieces stay the same as the text grows.
pub fn sentences(text: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur: Vec<&str> = vec![];
    let flush = |cur: &mut Vec<&str>, out: &mut Vec<String>| {
        if !cur.is_empty() {
            out.push(cur.join(" "));
            cur.clear();
        }
    };
    for w in text.split_whitespace() {
        cur.push(w);
        let end = w.ends_with(['.', '?', '!', '…']);
        let comma = w.ends_with([',', ';', ':']) && cur.len() >= MAX_WORDS / 2;
        if end || comma || cur.len() >= MAX_WORDS {
            flush(&mut cur, &mut out);
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// Remembers recent translations: the live phrase is translated again and again as it grows.
struct Cache {
    map: HashMap<String, String>,
    order: VecDeque<String>,
}

impl Cache {
    const CAP: usize = 256;

    fn new() -> Cache {
        Cache {
            map: HashMap::new(),
            order: VecDeque::new(),
        }
    }

    fn get(&mut self, en: &str, t: &mut impl Translate) -> String {
        if let Some(ru) = self.map.get(en) {
            return ru.clone();
        }
        let ru = t.translate(en);
        if self.order.len() >= Cache::CAP
            && let Some(old) = self.order.pop_front()
        {
            self.map.remove(&old);
        }
        self.order.push_back(en.to_string());
        self.map.insert(en.to_string(), ru.clone());
        ru
    }
}

pub struct Board {
    done: VecDeque<Line>,
    live: Option<Line>,
    cache: Cache,
    /// the language being spoken
    lang: String,
    /// the live text last translated, and when
    live_words: usize,
    live_at: Option<Instant>,
}

impl Default for Board {
    fn default() -> Self {
        Board::new()
    }
}

impl Board {
    pub fn new() -> Board {
        Board {
            done: VecDeque::new(),
            live: None,
            cache: Cache::new(),
            lang: String::new(),
            live_words: 0,
            live_at: None,
        }
    }

    fn translate_all(&mut self, parts: &[String], t: &mut impl Translate) -> String {
        parts
            .iter()
            .map(|p| self.cache.get(p, t))
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A finished phrase: each sentence of it becomes a line.
    pub fn commit(&mut self, en: &str, t: &mut impl Translate) {
        self.live = None;
        self.live_words = 0;
        self.live_at = None;
        for s in sentences(en) {
            let text = self.cache.get(&s, t);
            self.done.push_back(Line {
                original: s,
                text,
                lang: self.lang.clone(),
                live: false,
            });
        }
        while self.done.len() > SHOWN {
            self.done.pop_front();
        }
    }

    /// Whether the unfinished phrase changed enough to translate it again.
    pub fn wants_live(&self, en: &str, now: Instant) -> bool {
        let words = en.split_whitespace().count();
        if words == 0 {
            return self.live.is_some();
        }
        if words < LIVE_MIN_WORDS && self.live.is_none() {
            return false;
        }
        match (&self.live, self.live_at) {
            (Some(l), Some(at)) => {
                l.original != en
                    && (words >= self.live_words + LIVE_WORDS
                        || words < self.live_words
                        || now.duration_since(at) >= LIVE_EVERY)
            }
            _ => true,
        }
    }

    /// The phrase being spoken. Finished sentences inside it go through the cache, so mostly
    /// only the last piece is translated.
    pub fn live(&mut self, en: &str, t: &mut impl Translate, now: Instant) {
        let parts = sentences(en);
        if parts.is_empty() {
            self.live = None;
            return;
        }
        let text = self.translate_all(&parts, t);
        self.live_words = en.split_whitespace().count();
        self.live_at = Some(now);
        self.live = Some(Line {
            original: parts.join(" "),
            text,
            lang: self.lang.clone(),
            live: true,
        });
    }

    /// The last lines, oldest first: finished ones, then the one being spoken.
    pub fn view(&self) -> Vec<Line> {
        let mut v: Vec<Line> = self.done.iter().cloned().collect();
        if let Some(l) = &self.live {
            v.push(l.clone());
        }
        let skip = v.len().saturating_sub(SHOWN);
        v.split_off(skip)
    }

    /// The speaker switched language: translations of the old one no longer apply.
    pub fn set_lang(&mut self, lang: &str) {
        if self.lang != lang {
            self.lang = lang.to_string();
            self.cache = Cache::new();
        }
    }

    pub fn clear(&mut self) {
        self.done.clear();
        self.live = None;
        self.live_words = 0;
        self.live_at = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upper-cases and counts calls.
    #[derive(Default)]
    struct Fake {
        calls: Vec<String>,
    }
    impl Translate for Fake {
        fn translate(&mut self, en: &str) -> String {
            self.calls.push(en.to_string());
            en.to_uppercase()
        }
    }

    #[test]
    fn splits_sentences() {
        assert_eq!(
            sentences("Hello there. How are you? Fine"),
            vec!["Hello there.", "How are you?", "Fine"]
        );
        assert!(sentences("   ").is_empty());
    }

    #[test]
    fn cuts_long_sentences() {
        let long = (1..=40).map(|i| format!("w{i}")).collect::<Vec<_>>().join(" ");
        let parts = sentences(&long);
        assert_eq!(parts.len(), 3);
        assert!(parts.iter().all(|p| p.split_whitespace().count() <= MAX_WORDS));
        // a comma late enough ends a piece early
        let with_comma = "one two three four five six seven eight nine, ten eleven";
        assert_eq!(
            sentences(with_comma),
            vec!["one two three four five six seven eight nine,", "ten eleven"]
        );
        // an early comma does not
        assert_eq!(sentences("well, I think so"), vec!["well, I think so"]);
    }

    #[test]
    fn keeps_last_lines() {
        let mut b = Board::new();
        let mut t = Fake::default();
        b.commit("One. Two.", &mut t);
        b.commit("Three.", &mut t);
        let v = b.view();
        assert_eq!(v.len(), SHOWN);
        assert_eq!(v[0].text, "TWO.");
        assert_eq!(v[1].text, "THREE.");
        assert!(v.iter().all(|l| !l.live));
    }

    #[test]
    fn live_line_comes_last_and_reuses_translations() {
        let mut b = Board::new();
        let mut t = Fake::default();
        let now = Instant::now();
        b.commit("Done.", &mut t);
        b.live("First part. and then", &mut t, now);
        b.live("First part. and then more", &mut t, now);
        let v = b.view();
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].text, "DONE.");
        assert_eq!(v[1].text, "FIRST PART. AND THEN MORE");
        assert!(v[1].live);
        // "First part." was translated once
        assert_eq!(t.calls.iter().filter(|c| *c == "First part.").count(), 1);
        // the commit of the same text costs nothing new
        let before = t.calls.len();
        b.commit("First part.", &mut t);
        assert_eq!(t.calls.len(), before);
        assert!(b.view().iter().all(|l| !l.live));
    }

    #[test]
    fn live_translation_is_throttled() {
        let mut b = Board::new();
        let mut t = Fake::default();
        let now = Instant::now();
        // a lone first word waits
        assert!(!b.wants_live("hello", now));
        assert!(b.wants_live("hello all", now));
        b.live("hello all", &mut t, now);
        assert!(!b.wants_live("hello all", now));
        // one more word right away: wait
        assert!(!b.wants_live("hello all there", now));
        // two more words: go
        assert!(b.wants_live("hello all there friend", now));
        // or enough time passed
        assert!(b.wants_live("hello all there", now + LIVE_EVERY));
        // the recognizer took words back
        b.live("hello all there friend", &mut t, now);
        assert!(b.wants_live("hello", now));
    }

    #[test]
    fn empty_live_clears() {
        let mut b = Board::new();
        let mut t = Fake::default();
        b.live("hi", &mut t, Instant::now());
        b.live("", &mut t, Instant::now());
        assert!(b.view().is_empty());
        b.commit("a.", &mut t);
        b.clear();
        assert!(b.view().is_empty());
    }

    #[test]
    fn cache_is_bounded() {
        let mut c = Cache::new();
        let mut t = Fake::default();
        for i in 0..Cache::CAP + 10 {
            c.get(&format!("s{i}"), &mut t);
        }
        assert_eq!(c.map.len(), Cache::CAP);
        assert!(!c.map.contains_key("s0"));
    }

    #[test]
    fn language_switch_drops_old_translations() {
        let mut b = Board::new();
        let mut t = Fake::default();
        b.set_lang("es");
        b.commit("Hola.", &mut t);
        assert_eq!(b.view()[0].lang, "es");
        b.set_lang("it");
        b.commit("Hola.", &mut t);
        // translated again: the same words mean something else in another language
        assert_eq!(t.calls.iter().filter(|c| *c == "Hola.").count(), 2);
        assert_eq!(b.view()[1].lang, "it");
    }
}
