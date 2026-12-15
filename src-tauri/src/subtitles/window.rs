//! The `subtitles` overlay: a transparent, click-through window at the bottom of the screen,
//! created on first use. Callers must not be on the main thread (window creation waits for it).
use super::SubtitleSettings;
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};

const LABEL: &str = "subtitles";

/// Window size in logical px for the settings: two Russian lines, plus two small English ones.
pub(crate) fn size(s: &SubtitleSettings, screen_w: f64) -> (f64, f64) {
    let fs = s.font_size.clamp(14, 64) as f64;
    let lines = if s.original { 2.6 + 1.7 } else { 2.6 };
    let w = (screen_w * 0.8).min(fs * 44.0).max(320.0).min(screen_w);
    (w.round(), (fs * lines + 40.0).round())
}

fn monitor(app: &AppHandle) -> Option<tauri::Monitor> {
    let cursor = app.cursor_position().ok();
    let monitors = app.available_monitors().unwrap_or_default();
    cursor
        .and_then(|c| {
            monitors
                .iter()
                .find(|m| {
                    let (p, z) = (m.position(), m.size());
                    c.x >= p.x as f64
                        && c.x < (p.x + z.width as i32) as f64
                        && c.y >= p.y as f64
                        && c.y < (p.y + z.height as i32) as f64
                })
                .cloned()
        })
        .or_else(|| app.primary_monitor().ok().flatten())
}

fn get_or_create(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window(LABEL) {
        return Some(w);
    }
    let w = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html#/subtitles".into()))
        .title("dictt subtitles")
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .focused(false)
        .resizable(false)
        .visible(false)
        .inner_size(800.0, 120.0)
        .build()
        .map_err(|e| log::error!("subtitles window: {e}"))
        .ok()?;
    let _ = w.set_ignore_cursor_events(true);
    let _ = w.set_visible_on_all_workspaces(true);
    #[cfg(target_os = "windows")]
    let _ = w.set_focusable(false);
    #[cfg(target_os = "macos")]
    {
        // a panel can float over full-screen apps (a video, a call); AppKit wants the main thread
        let panel = w.clone();
        let _ = app.run_on_main_thread(move || crate::fullscreen::make_panel(&panel));
    }
    Some(w)
}

/// Bottom centre of the screen the user works on, above the Dock / taskbar.
pub fn place(app: &AppHandle, s: &SubtitleSettings) {
    let (Some(w), Some(m)) = (app.get_webview_window(LABEL), monitor(app)) else {
        return;
    };
    let scale = m.scale_factor();
    let area = m.work_area();
    let (lw, lh) = size(s, area.size.width as f64 / scale);
    let (pw, ph) = ((lw * scale) as u32, (lh * scale) as u32);
    let x = area.position.x + (area.size.width as i32 - pw as i32) / 2;
    let y = area.position.y + area.size.height as i32 - ph as i32 - (24.0 * scale) as i32;
    let _ = w.set_size(PhysicalSize::new(pw, ph));
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

pub fn show(app: &AppHandle, s: &SubtitleSettings) {
    if get_or_create(app).is_none() {
        return;
    }
    place(app, s);
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.show();
        let _ = w.set_always_on_top(true);
    }
}

pub fn hide(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.hide();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_follows_font_and_screen() {
        let mut s = SubtitleSettings::default();
        let (w, h) = size(&s, 1440.0);
        assert!((320.0..=1440.0 * 0.8).contains(&w));
        s.original = true;
        let (_, h2) = size(&s, 1440.0);
        assert!(h2 > h);
        s.font_size = 200;
        let (w3, _) = size(&s, 800.0);
        assert!(w3 <= 800.0);
    }
}
