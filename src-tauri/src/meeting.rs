//! Meeting recording: the microphone ("Я") and what the computer plays ("Собеседники") are recognized
//! separately and written, as they come, to a Markdown file with times; at the end an AI summary goes on top.
use crate::asr::{AudioSink, Segment, SegmentStream};
use crate::audio::Recorder;
use crate::settings;
use crate::system_audio::SystemAudio;
use chrono::{DateTime, Datelike, Local, Timelike};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Who {
    Me,
    Them,
}

impl Who {
    fn label(self) -> &'static str {
        match self {
            Who::Me => "Я",
            Who::Them => "Собеседники",
        }
    }
}

#[derive(Clone, Debug)]
struct Line {
    who: Who,
    start: f32,
    end: f32,
    text: String,
}

struct Doc {
    path: PathBuf,
    started: DateTime<Local>,
    lines: Vec<Line>,
    /// seconds; None while recording
    duration: Option<f32>,
    title: Option<String>,
    summary: Option<String>,
    note: Option<String>,
    them: bool,
}

struct Running {
    started: Instant,
    doc: Arc<Mutex<Doc>>,
    mic: Option<Recorder>,
    system: Option<SystemAudio>,
    mic_asr: SegmentStream,
    system_asr: Option<SegmentStream>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);
static SUMMARIZING: Mutex<Option<String>> = Mutex::new(None);

#[derive(Serialize, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub recording: bool,
    /// unix ms
    pub started_at: Option<i64>,
    pub path: Option<String>,
    /// the other people's sound is recorded too
    pub system_audio: bool,
    /// a warning, e.g. why the others' sound is not recorded
    pub warning: Option<String>,
    /// the AI summary of this file is being written
    pub summarizing: Option<String>,
}

pub fn status() -> Status {
    let summarizing = SUMMARIZING
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let g = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
    let Some(r) = g.as_ref() else {
        return Status {
            summarizing,
            ..Default::default()
        };
    };
    let doc = r.doc.lock().unwrap_or_else(|e| e.into_inner());
    Status {
        recording: true,
        started_at: Some(doc.started.timestamp_millis()),
        path: Some(doc.path.to_string_lossy().into()),
        system_audio: r.system.is_some(),
        warning: doc.note.clone(),
        summarizing,
    }
}

pub fn recording() -> bool {
    RUNNING.lock().map(|g| g.is_some()).unwrap_or(false)
}

fn emit_status(app: &AppHandle) {
    let _ = app.emit("meeting://status", status());
    crate::tray::set_meeting(app, recording());
}

pub fn folder(app: &AppHandle) -> PathBuf {
    let custom = settings::current(app).meetings.folder;
    if !custom.trim().is_empty() {
        return PathBuf::from(custom.trim());
    }
    app.path()
        .document_dir()
        .or_else(|_| app.path().home_dir())
        .unwrap_or_default()
        .join("dictt")
        .join("Встречи")
}

/// Keeps the recognizer's clock on the wall clock: Windows loopback sends nothing while nothing plays.
fn steady(sink: AudioSink, started: Instant) -> impl FnMut(Vec<f32>) + Send + 'static {
    let mut fed: u64 = 0;
    move |chunk: Vec<f32>| {
        let due = (started.elapsed().as_secs_f64() * tinyasr::SAMPLE_RATE as f64) as u64;
        let behind = due.saturating_sub(fed + chunk.len() as u64);
        if behind > tinyasr::SAMPLE_RATE as u64 / 2 {
            sink.push(vec![0.0; behind as usize]);
            fed += behind;
        }
        fed += chunk.len() as u64;
        sink.push(chunk);
    }
}

pub fn start(app: &AppHandle) -> Result<(), String> {
    let mut g = RUNNING.lock().map_err(|e| e.to_string())?;
    if g.is_some() {
        return Ok(());
    }
    if !crate::asr::loaded() {
        return Err("Модель распознавания ещё загружается, попробуйте через пару секунд".into());
    }
    let s = settings::current(app);
    let dir = folder(app);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Папка встреч: {e}"))?;
    let now = Local::now();
    let path = unique(&dir, &file_name(&now, None));
    let doc = Arc::new(Mutex::new(Doc {
        path: path.clone(),
        started: now,
        lines: vec![],
        duration: None,
        title: None,
        summary: None,
        note: None,
        them: false,
    }));
    let started = Instant::now();

    let on_segment = |who: Who| {
        let doc = doc.clone();
        let app = app.clone();
        move |seg: Segment| {
            let mut d = doc.lock().unwrap_or_else(|e| e.into_inner());
            let line = Line {
                who,
                start: seg.start,
                end: seg.end,
                text: seg.text,
            };
            let _ = app.emit(
                "meeting://line",
                serde_json::json!({ "who": who.label(), "at": line.start, "text": line.text }),
            );
            d.lines.push(line);
            write(&d);
        }
    };

    let mic_asr = SegmentStream::start(&s.language, on_segment(Who::Me))
        .ok_or("Не удалось запустить распознавание")?;
    let mic = Recorder::start(&s.microphone, steady(mic_asr.sink(), started))?;

    let (system, system_asr) = if s.meetings.system_audio {
        match SegmentStream::start(&s.language, on_segment(Who::Them)) {
            Some(asr) => match SystemAudio::start(steady(asr.sink(), started)) {
                Ok(sys) => (Some(sys), Some(asr)),
                Err(e) => {
                    log::warn!("meeting: no system audio: {e}");
                    asr.finish();
                    doc.lock().unwrap_or_else(|e| e.into_inner()).note =
                        Some(format!("Пишется только микрофон: {e}"));
                    (None, None)
                }
            },
            None => (None, None),
        }
    } else {
        (None, None)
    };
    {
        let mut d = doc.lock().unwrap_or_else(|e| e.into_inner());
        d.them = system.is_some();
        write(&d);
    }
    log::info!("meeting started (system audio: {})", system.is_some());
    *g = Some(Running {
        started,
        doc,
        mic: Some(mic),
        system,
        mic_asr,
        system_asr,
    });
    drop(g);
    emit_status(app);
    tick(app);
    if !s.meetings.consent_seen {
        let mut s = s;
        s.meetings.consent_seen = true;
        let _ = crate::commands::commit(app, &s);
    }
    Ok(())
}

/// Stops recording, finishes the file, then writes the AI summary in the background.
pub fn stop(app: &AppHandle) -> Result<Option<String>, String> {
    let Some(mut r) = RUNNING.lock().map_err(|e| e.to_string())?.take() else {
        return Ok(None);
    };
    emit_status(app);
    // stop the sound first, then let recognition finish what it already has
    r.mic.take();
    r.system.take();
    r.mic_asr.finish();
    if let Some(a) = r.system_asr {
        a.finish();
    }
    let duration = r.started.elapsed().as_secs_f32();
    let (path, transcript) = {
        let mut d = r.doc.lock().unwrap_or_else(|e| e.into_inner());
        d.duration = Some(duration);
        write(&d);
        (d.path.clone(), plain(&d))
    };
    log::info!("meeting stopped after {duration:.0} s");
    let s = settings::current(app);
    let wants_summary = s.meetings.summary && !transcript.trim().is_empty() && ai_ready(&s.ai);
    if wants_summary {
        *SUMMARIZING.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(path.to_string_lossy().into());
        emit_status(app);
        let app = app.clone();
        let doc = r.doc.clone();
        std::thread::spawn(move || {
            let result = crate::ai::summarize_meeting(&s.ai, &transcript);
            let mut d = doc.lock().unwrap_or_else(|e| e.into_inner());
            match result {
                Ok((title, summary)) => {
                    d.summary = Some(summary);
                    if let Some(t) = title {
                        let named = unique(
                            d.path.parent().unwrap_or(Path::new(".")),
                            &file_name(&d.started, Some(&t)),
                        );
                        if std::fs::rename(&d.path, &named).is_ok() {
                            d.path = named;
                        }
                        d.title = Some(t);
                    }
                }
                Err(e) => {
                    log::warn!("meeting summary failed: {e}");
                    d.note = Some(format!("ИИ-разбор не получился: {e}"));
                }
            }
            write(&d);
            *SUMMARIZING.lock().unwrap_or_else(|e| e.into_inner()) = None;
            let _ = app.emit("meeting://saved", d.path.to_string_lossy().to_string());
            emit_status(&app);
        });
    } else {
        let _ = app.emit("meeting://saved", path.to_string_lossy().to_string());
    }
    Ok(Some(path.to_string_lossy().into()))
}

pub fn toggle(app: &AppHandle) {
    let r = if recording() {
        stop(app).map(|_| ())
    } else {
        start(app)
    };
    if let Err(e) = r {
        log::error!("meeting: {e}");
        let _ = app.emit("meeting://error", e);
        crate::tray::show_settings(app);
    }
}

fn ai_ready(ai: &crate::ai::AiSettings) -> bool {
    !ai.provider.needs_key() || crate::ai::has_key(ai.provider)
}

/// Updates the menu bar clock while recording.
fn tick(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        loop {
            let elapsed = {
                let g = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
                match g.as_ref() {
                    Some(r) => r.started.elapsed(),
                    None => break,
                }
            };
            crate::tray::set_meeting_time(&app, Some(elapsed));
            std::thread::sleep(Duration::from_millis(1000));
        }
    });
}

// ---- the file ----

const MONTHS: [&str; 12] = [
    "января",
    "февраля",
    "марта",
    "апреля",
    "мая",
    "июня",
    "июля",
    "августа",
    "сентября",
    "октября",
    "ноября",
    "декабря",
];

fn file_name(at: &DateTime<Local>, title: Option<&str>) -> String {
    let title: String = title
        .unwrap_or("Встреча")
        .chars()
        .map(|c| {
            if "/\\:*?\"<>|\n\r\t".contains(c) {
                ' '
            } else {
                c
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let title: String = title.chars().take(80).collect();
    format!(
        "{} {}.md",
        at.format("%Y-%m-%d %H-%M"),
        if title.is_empty() {
            "Встреча".into()
        } else {
            title
        }
    )
}

fn unique(dir: &Path, name: &str) -> PathBuf {
    let p = dir.join(name);
    if !p.exists() {
        return p;
    }
    let stem = name.trim_end_matches(".md");
    (2..)
        .map(|i| dir.join(format!("{stem} ({i}).md")))
        .find(|p| !p.exists())
        .unwrap_or(p)
}

fn clock(secs: f32) -> String {
    let s = secs.max(0.0) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

fn minutes(secs: f32) -> String {
    let m = (secs / 60.0).round() as u64;
    if m < 60 {
        format!("{} мин", m.max(1))
    } else {
        format!("{} ч {} мин", m / 60, m % 60)
    }
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 1)
        .map(String::from)
        .collect()
}

/// The microphone also hears the others when they come out of the speakers: drop those copies.
fn is_echo(me: &Line, them: &[&Line]) -> bool {
    let mine = words(&me.text);
    if mine.is_empty() {
        return false;
    }
    them.iter().any(|t| {
        let overlap = me.end.min(t.end + 1.0) - me.start.max(t.start - 1.0);
        if overlap <= 0.0 {
            return false;
        }
        let theirs = words(&t.text);
        let shared = mine.iter().filter(|w| theirs.contains(w)).count();
        shared as f32 >= mine.len() as f32 * 0.6
    })
}

/// Lines in time order, echoes dropped, a speaker's sentences in a row joined.
fn turns(d: &Doc) -> Vec<Line> {
    let them: Vec<&Line> = d.lines.iter().filter(|l| l.who == Who::Them).collect();
    let mut lines: Vec<Line> = d
        .lines
        .iter()
        .filter(|l| l.who == Who::Them || !is_echo(l, &them))
        .cloned()
        .collect();
    lines.sort_by(|a, b| a.start.total_cmp(&b.start));
    let mut out: Vec<Line> = vec![];
    for l in lines {
        match out.last_mut() {
            Some(prev) if prev.who == l.who && l.start - prev.end < 4.0 => {
                prev.text.push(' ');
                prev.text.push_str(&l.text);
                prev.end = prev.end.max(l.end);
            }
            _ => out.push(l),
        }
    }
    out
}

fn plain(d: &Doc) -> String {
    turns(d)
        .iter()
        .map(|l| format!("[{}] {}: {}", clock(l.start), l.who.label(), l.text))
        .collect::<Vec<_>>()
        .join("\n")
}

fn render(d: &Doc) -> String {
    let when = format!(
        "{} {}, {:02}:{:02}",
        d.started.day(),
        MONTHS[d.started.month0() as usize],
        d.started.hour(),
        d.started.minute()
    );
    let title = d.title.clone().unwrap_or_else(|| format!("Встреча {when}"));
    let participants = if d.them {
        "[Я, Собеседники]"
    } else {
        "[Я]"
    };
    let mut out = format!(
        "---\ntitle: \"{}\"\ndate: {}\n",
        title.replace('"', "'"),
        d.started.format("%Y-%m-%d %H:%M")
    );
    if let Some(dur) = d.duration {
        out += &format!("duration: {}\n", minutes(dur));
    }
    out += &format!(
        "participants: {participants}\ntags: [встреча]\nsource: dictt\n---\n\n# {title}\n\n"
    );
    if d.title.is_some() {
        out += &format!("*{when}*\n\n");
    }
    if d.duration.is_none() {
        out += "> Идёт запись…\n\n";
    }
    if let Some(n) = &d.note {
        out += &format!("> {n}\n\n");
    }
    if let Some(s) = &d.summary {
        out += s.trim();
        out += "\n\n";
    }
    out += "## Расшифровка\n\n";
    for l in turns(d) {
        out += &format!("**[{}] {}:** {}\n\n", clock(l.start), l.who.label(), l.text);
    }
    out
}

fn write(d: &Doc) {
    // write next to it and rename: an editor open on the file never sees half of it
    let tmp = d.path.with_extension("md.part");
    if std::fs::write(&tmp, render(d)).is_ok() {
        let _ = std::fs::rename(&tmp, &d.path);
    }
}

// ---- the list ----

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeetingFile {
    pub path: String,
    pub title: String,
    pub date: String,
    pub duration: Option<String>,
    /// the first line of «Кратко»
    pub summary: Option<String>,
    /// unix ms of the last change
    pub modified: i64,
}

fn front(text: &str, key: &str) -> Option<String> {
    let body = text.strip_prefix("---\n")?;
    let end = body.find("\n---")?;
    body[..end].lines().find_map(|l| {
        l.strip_prefix(key)
            .and_then(|r| r.strip_prefix(':'))
            .map(|v| v.trim().trim_matches('"').to_string())
    })
}

pub fn list(app: &AppHandle) -> Vec<MeetingFile> {
    let Ok(entries) = std::fs::read_dir(folder(app)) else {
        return vec![];
    };
    let mut out: Vec<MeetingFile> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        .filter_map(|e| {
            let path = e.path();
            let text = std::fs::read_to_string(&path).ok()?;
            if front(&text, "source").as_deref() != Some("dictt") {
                return None;
            }
            let modified = e
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .map(|t| DateTime::<Local>::from(t).timestamp_millis())
                .unwrap_or(0);
            let summary = text.split_once("## Кратко").and_then(|(_, r)| {
                r.lines()
                    .map(str::trim)
                    .find(|l| !l.is_empty() && !l.starts_with('#'))
                    .map(String::from)
            });
            Some(MeetingFile {
                path: path.to_string_lossy().into(),
                title: front(&text, "title").unwrap_or_else(|| {
                    path.file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into()
                }),
                date: front(&text, "date").unwrap_or_default(),
                duration: front(&text, "duration"),
                summary,
                modified,
            })
        })
        .collect();
    out.sort_by(|a, b| b.date.cmp(&a.date).then(b.modified.cmp(&a.modified)));
    out.truncate(300);
    out
}

/// Opens a meeting file (or the folder) in the system's default app; only inside the meetings folder.
pub fn open(app: &AppHandle, path: Option<&str>) -> Result<(), String> {
    let dir = folder(app);
    let _ = std::fs::create_dir_all(&dir);
    let target = match path {
        Some(p) => {
            let p = PathBuf::from(p);
            if p.parent() != Some(dir.as_path()) || p.extension().is_none_or(|x| x != "md") {
                return Err("Файл не из папки встреч".into());
            }
            p
        }
        None => dir,
    };
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(&target).spawn();
    #[cfg(target_os = "windows")]
    let r = std::process::Command::new("explorer").arg(&target).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let r = std::process::Command::new("xdg-open").arg(&target).spawn();
    r.map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(who: Who, start: f32, end: f32, text: &str) -> Line {
        Line {
            who,
            start,
            end,
            text: text.into(),
        }
    }

    fn doc(lines: Vec<Line>) -> Doc {
        Doc {
            path: PathBuf::from("/tmp/x.md"),
            started: Local::now(),
            lines,
            duration: Some(125.0),
            title: None,
            summary: None,
            note: None,
            them: true,
        }
    }

    #[test]
    fn echo_of_the_speakers_is_dropped() {
        let d = doc(vec![
            line(
                Who::Them,
                10.0,
                13.0,
                "Давайте обсудим макеты экрана настроек",
            ),
            line(Who::Me, 10.2, 13.1, "давайте обсудим макеты экрана"),
            line(Who::Me, 15.0, 16.0, "Да, я посмотрел"),
        ]);
        let t = turns(&d);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].who, Who::Them);
        assert_eq!(t[1].text, "Да, я посмотрел");
    }

    #[test]
    fn a_speakers_sentences_are_joined_and_sorted() {
        let d = doc(vec![
            line(Who::Me, 5.0, 6.0, "Второе."),
            line(Who::Me, 1.0, 4.0, "Первое."),
            line(Who::Them, 20.0, 21.0, "Ответ."),
        ]);
        let t = turns(&d);
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].text, "Первое. Второе.");
        let md = render(&d);
        assert!(md.starts_with("---\ntitle: \"Встреча "));
        assert!(md.contains("duration: 2 мин\n"));
        assert!(md.contains("**[00:00:01] Я:** Первое. Второе."));
        assert!(md.contains("**[00:00:20] Собеседники:** Ответ."));
        assert_eq!(front(&md, "source").as_deref(), Some("dictt"));
    }

    #[test]
    fn file_names_are_safe() {
        let at = Local::now();
        let n = file_name(&at, Some("План: релиз 1.0 / дизайн?"));
        assert!(n.ends_with(" План релиз 1.0 дизайн.md"), "{n}");
        assert!(file_name(&at, Some("  ")).ends_with(" Встреча.md"));
    }

    /// Plays a phrase through the speakers and reads it back from the system audio.
    /// macOS asks for «Запись системного звука» the first time.
    /// `DICTT_SYSTEM_AUDIO=1 cargo test system_audio -- --include-ignored --nocapture`
    #[test]
    #[ignore = "plays sound, needs the models and the system audio permission"]
    #[cfg(target_os = "macos")]
    fn system_audio_transcribes_what_plays() {
        // CI machines have no speakers and no permission: run by hand, DICTT_SYSTEM_AUDIO=1
        if std::env::var("DICTT_SYSTEM_AUDIO").is_err() {
            return;
        }
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../models");
        crate::asr::load_files(&root.join("en-ru-uk.tzf"), &root.join("silero_vad.onnx"))
            .expect("models");
        let got = Arc::new(Mutex::new(Vec::<String>::new()));
        let g = got.clone();
        let asr = SegmentStream::start("ru", move |s| {
            g.lock()
                .unwrap()
                .push(format!("[{:.1}] {}", s.start, s.text))
        })
        .expect("asr");
        let peak = Arc::new(Mutex::new(0f32));
        let p = peak.clone();
        let sink = asr.sink();
        let started = Instant::now();
        let mut feed = steady(sink, started);
        let sys = SystemAudio::start(move |c| {
            let r = crate::audio::rms(&c);
            let mut m = p.lock().unwrap();
            *m = m.max(r);
            feed(c);
        })
        .expect("tap");
        std::thread::sleep(Duration::from_millis(500));
        let status = std::process::Command::new("say")
            .args([
                "-v",
                "Milena",
                "[[volm 0.35]] Привет, это проверка записи встречи.",
            ])
            .status()
            .expect("say");
        assert!(status.success());
        std::thread::sleep(Duration::from_millis(800));
        drop(sys);
        asr.finish();
        let text = got.lock().unwrap().join(" ");
        println!("peak {:.4}; TRANSCRIPT: {text}", peak.lock().unwrap());
        assert!(
            *peak.lock().unwrap() > 0.001,
            "silence: no permission or nothing played"
        );
        assert!(text.to_lowercase().contains("провер"), "{text}");
    }
}
