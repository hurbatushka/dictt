use crate::{dictation, settings, updater};
use std::sync::Mutex;
use tauri::image::Image;
use tauri::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::{TrayIcon, TrayIconBuilder};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Default)]
struct TrayState {
    status_text: String,
    update: Option<String>,
    status: Option<MenuItem<tauri::Wry>>,
    start: Option<MenuItem<tauri::Wry>>,
    listening: bool,
    ai: Option<CheckMenuItem<tauri::Wry>>,
    meeting: Option<MenuItem<tauri::Wry>>,
    meeting_on: bool,
}

static TRAY: Mutex<Option<TrayState>> = Mutex::new(None);

fn tray_icon(app: &AppHandle) -> Option<TrayIcon> {
    app.tray_by_id("main")
}

fn ready_text(app: &AppHandle) -> String {
    format!("Готов · {}", settings::current(app).hotkey.label)
}

fn start_text(listening: bool) -> &'static str {
    if listening {
        "Остановить диктовку"
    } else {
        "Начать диктовку"
    }
}

/// The «Начать / Остановить диктовку» item follows the dictation, whatever started it.
pub fn set_listening(listening: bool) {
    let mut g = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(st) = g.as_mut()
        && st.listening != listening
    {
        st.listening = listening;
        if let Some(item) = &st.start {
            let _ = item.set_text(start_text(listening));
        }
    }
}

fn meeting_text(on: bool) -> &'static str {
    if on {
        "Остановить запись встречи"
    } else {
        "Записать встречу"
    }
}

/// The meeting item and the menu bar clock follow the meeting recording.
pub fn set_meeting(app: &AppHandle, on: bool) {
    let mut g = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(st) = g.as_mut()
        && st.meeting_on != on
    {
        st.meeting_on = on;
        if let Some(item) = &st.meeting {
            let _ = item.set_text(meeting_text(on));
        }
    }
    drop(g);
    if !on {
        set_meeting_time(app, None);
    }
}

pub fn set_meeting_time(app: &AppHandle, elapsed: Option<std::time::Duration>) {
    let Some(tray) = tray_icon(app) else { return };
    let text = elapsed.map(|d| {
        let s = d.as_secs();
        if s >= 3600 {
            format!("● {}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
        } else {
            format!("● {:02}:{:02}", s / 60, s % 60)
        }
    });
    #[cfg(target_os = "macos")]
    let _ = tray.set_title(text.as_deref());
    let tip = match &text {
        Some(t) => format!("dictt · запись встречи {}", t.trim_start_matches("● ")),
        None => "dictt".into(),
    };
    let _ = tray.set_tooltip(Some(tip));
}

fn build_menu(app: &AppHandle, st: &mut TrayState) -> tauri::Result<Menu<tauri::Wry>> {
    let status = MenuItem::with_id(app, "status", &st.status_text, false, None::<&str>)?;
    let start = MenuItem::with_id(app, "start", start_text(st.listening), true, None::<&str>)?;
    let meeting = MenuItem::with_id(
        app,
        "meeting",
        meeting_text(st.meeting_on),
        true,
        None::<&str>,
    )?;
    let ai = CheckMenuItem::with_id(
        app,
        "ai",
        "ИИ-обработка",
        true,
        settings::current(app).ai.enabled,
        None::<&str>,
    )?;
    let copy = MenuItem::with_id(app, "copy", "Скопировать последнее", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Настройки…", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Выйти из dictt", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;
    let menu = Menu::new(app)?;
    menu.append_items(&[&status, &start, &meeting, &ai, &copy, &sep1])?;
    if let Some(v) = &st.update {
        menu.append(&MenuItem::with_id(
            app,
            "update",
            format!("Обновить до {v}"),
            true,
            None::<&str>,
        )?)?;
    }
    menu.append_items(&[&settings_item, &sep2, &quit])?;
    st.status = Some(status);
    st.start = Some(start);
    st.ai = Some(ai);
    st.meeting = Some(meeting);
    Ok(menu)
}

pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let mut st = TrayState {
        status_text: ready_text(app),
        ..Default::default()
    };
    let menu = build_menu(app, &mut st)?;
    *TRAY.lock().unwrap_or_else(|e| e.into_inner()) = Some(st);
    // Windows does not recolor template icons for a light taskbar. Use the
    // desktop artwork, including its dark background, so the white mark stays visible.
    #[cfg(target_os = "windows")]
    let icon = Image::from_bytes(include_bytes!("../icons/64x64.png"))?;
    #[cfg(not(target_os = "windows"))]
    let icon = Image::from_bytes(include_bytes!("../icons/tray.png"))?;
    TrayIconBuilder::with_id("main")
        .icon_templated(icon)
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(on_menu_event)
        .build(app)?;
    Ok(())
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match event.id().as_ref() {
        // never touch the dictation lock on the main thread: it may be held by a thread waiting for it
        "start" => {
            let d = dictation::get(app);
            std::thread::spawn(move || d.toggle());
        }
        "meeting" => {
            let app = app.clone();
            std::thread::spawn(move || {
                // the first time, the settings explain that the others must know they are recorded
                if !crate::meeting::recording() && !settings::current(&app).meetings.consent_seen {
                    show_settings(&app);
                    let _ = app.emit("meeting://consent", ());
                    return;
                }
                crate::meeting::toggle(&app);
            });
        }
        "copy" => {
            let d = dictation::get(app);
            std::thread::spawn(move || {
                if let Some(t) = d.last_text() {
                    let _ = crate::insert::copy_to_clipboard(&t);
                }
            });
        }
        "ai" => {
            let app = app.clone();
            std::thread::spawn(move || {
                let mut s = settings::current(&app);
                s.ai.enabled = !s.ai.enabled;
                if let Err(e) = crate::commands::commit(&app, &s) {
                    log::warn!("toggle ai failed: {e}");
                    set_ai_checked(!s.ai.enabled);
                }
            });
        }
        "settings" => show_settings(app),
        "update" => updater::install_in_background(app),
        "quit" => app.exit(0),
        _ => {}
    }
}

pub fn show_settings(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("settings") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn set_status(app: &AppHandle, text: Option<&str>) {
    let text = text.map(String::from).unwrap_or_else(|| ready_text(app));
    let mut g = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(st) = g.as_mut() {
        st.status_text = text.clone();
        if let Some(item) = &st.status {
            let _ = item.set_text(text);
        }
    }
}

pub fn set_update(app: &AppHandle, version: Option<String>) {
    let mut g = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    let Some(st) = g.as_mut() else { return };
    st.update = version;
    if let (Ok(menu), Some(tray)) = (build_menu(app, st), tray_icon(app)) {
        let _ = tray.set_menu(Some(menu));
    }
}

/// Keeps the tray check mark in sync with `ai.enabled`.
pub fn set_ai_checked(on: bool) {
    let g = TRAY.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(item) = g.as_ref().and_then(|st| st.ai.as_ref()) {
        let _ = item.set_checked(on);
    }
}
