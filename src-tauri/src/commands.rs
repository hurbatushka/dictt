use crate::settings::{self, Hotkey, Settings, SettingsState};
use crate::{
    ai, asr, audio, dictation, gigaam, history, hotkey, insert, permissions, tray, updater,
};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt;

#[tauri::command]
pub fn get_settings(app: AppHandle, state: State<SettingsState>) -> Settings {
    let mut s = state.0.lock().map(|g| g.clone()).unwrap_or_default();
    if let Ok(real) = app.autolaunch().is_enabled() {
        s.launch_at_login = real;
    }
    s
}

pub fn sync_autostart(app: &AppHandle, want: bool) {
    let m = app.autolaunch();
    let r = match (want, m.is_enabled().unwrap_or(!want)) {
        (true, false) => m.enable(),
        (false, true) => m.disable(),
        _ => Ok(()),
    };
    if let Err(e) = r {
        log::warn!("autostart sync failed: {e}");
    }
}

pub fn apply(app: &AppHandle, s: &Settings) {
    hotkey::configure(s);
    #[cfg(target_os = "macos")]
    {
        let policy = if s.show_in_dock {
            tauri::ActivationPolicy::Regular
        } else {
            tauri::ActivationPolicy::Accessory
        };
        let _ = app.set_activation_policy(policy);
    }
    tray::set_status(app, None);
    tray::set_ai_checked(s.ai.enabled);
    crate::subtitles::apply(app, &s.subtitles);
}

/// Saves, stores, applies and broadcasts new settings (shared by the UI command and the tray).
pub fn commit(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    settings::save(app, settings)?;
    if let Some(state) = app.try_state::<SettingsState>()
        && let Ok(mut g) = state.0.lock()
    {
        *g = settings.clone();
    }
    apply(app, settings);
    sync_autostart(app, settings.launch_at_login);
    let _ = app.emit("settings://changed", settings);
    Ok(())
}

#[tauri::command]
pub async fn set_settings(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    commit(&app, &settings)?;
    Ok(settings)
}

#[tauri::command]
pub async fn capture_hotkey() -> Result<Hotkey, String> {
    tauri::async_runtime::spawn_blocking(|| hotkey::capture(Duration::from_secs(10)))
        .await
        .map_err(|e| e.to_string())?
}

/// Enumerate audio input devices off the window thread.
#[tauri::command]
pub async fn list_microphones() -> Result<Vec<audio::Microphone>, String> {
    blocking(audio::microphones).await?
}

#[tauri::command]
pub async fn test_microphone(
    app: AppHandle,
    microphone: String,
    test_id: String,
) -> Result<audio::MicrophoneTestResult, String> {
    let test = dictation::get(&app).begin_mic_test(test_id.clone())?;
    let event_id = test_id.clone();
    blocking(move || {
        audio::test_microphone(&microphone, test, move |level| {
            let _ = app.emit_to(
                "settings",
                "microphone://test-level",
                serde_json::json!({ "testId": event_id, "level": level }),
            );
        })
    })
    .await?
}

#[tauri::command]
pub fn stop_microphone_test(test_id: String) {
    audio::stop_microphone_test(&test_id);
}

/// Ends a capture early: the settings window caught the key itself.
#[tauri::command]
pub fn cancel_hotkey_capture() {
    hotkey::cancel_capture();
}

/// Builds a hotkey from a platform key code caught by the settings window.
#[tauri::command]
pub fn hotkey_from_code(code: u32, mods: Option<Vec<u32>>) -> Hotkey {
    let mut keys = mods.unwrap_or_default();
    keys.push(code);
    log::info!("hotkey capture: window caught codes {keys:?}");
    hotkey::from_codes(&keys)
}

#[tauri::command]
pub fn get_model_info() -> asr::ModelInfo {
    asr::model_info()
}

/// Speech models: which are downloaded and which one is active.
#[tauri::command]
pub fn speech_models(app: AppHandle) -> Vec<asr::SpeechModel> {
    asr::list(&app)
}

/// Downloads the model for a speech language if needed and switches to it.
#[tauri::command]
pub async fn prepare_language(app: AppHandle, lang: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || asr::prepare(&app, &lang))
        .await
        .map_err(|e| e.to_string())?
}

/// GigaAM recognizers dictation can use instead of tinyasr, and which are downloaded.
#[tauri::command]
pub fn recognizers(app: AppHandle) -> Vec<gigaam::RecognizerInfo> {
    gigaam::list(&app)
}

/// Downloads a recognizer if needed and loads it; an empty id goes back to tinyasr.
#[tauri::command]
pub async fn prepare_recognizer(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || gigaam::prepare(&app, &id))
        .await
        .map_err(|e| e.to_string())?
}

/// Deletes a downloaded recognizer that is not the chosen one.
#[tauri::command]
pub async fn remove_recognizer(app: AppHandle, id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || gigaam::remove(&app, &id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn permissions_status() -> permissions::PermissionsStatus {
    permissions::status()
}

/// Shows the macOS dialog that leads to Accessibility settings.
#[tauri::command]
pub async fn request_accessibility() -> bool {
    permissions::accessibility(true)
}

/// Restarts dictt: the macOS key listener only starts hearing keys after a restart
/// once «Мониторинг ввода» is granted.
#[tauri::command]
pub fn restart_app(app: AppHandle) {
    app.restart();
}

#[tauri::command]
pub async fn open_permission_settings(kind: String) {
    permissions::open_settings(&kind);
}

#[tauri::command]
pub async fn start_dictation(app: AppHandle) {
    dictation::get(&app).start();
}

#[tauri::command]
pub async fn stop_dictation(app: AppHandle) {
    dictation::get(&app).stop();
}

#[tauri::command]
pub async fn cancel_dictation(app: AppHandle) {
    dictation::get(&app).cancel();
}

#[tauri::command]
pub async fn get_last_text(app: AppHandle) -> Option<String> {
    dictation::get(&app).last_text()
}

#[tauri::command]
pub async fn check_update(app: AppHandle) -> updater::CheckResult {
    updater::check_and_announce(&app).await
}

#[tauri::command]
pub async fn install_update(app: AppHandle) -> Result<(), String> {
    updater::install(&app).await
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn set_ai_key(provider: String, key: String) -> Result<(), String> {
    let p = ai::Provider::parse(&provider)?;
    blocking(move || ai::set_key(p, &key)).await?
}

#[tauri::command]
pub async fn has_ai_key(provider: String) -> Result<bool, String> {
    let p = ai::Provider::parse(&provider)?;
    blocking(move || ai::has_key(p)).await
}

#[tauri::command]
pub async fn list_ai_models(
    app: AppHandle,
    provider: String,
    base_url: Option<String>,
) -> Result<Vec<String>, String> {
    let mut cfg = settings::current(&app).ai;
    cfg.provider = ai::Provider::parse(&provider)?;
    if let Some(u) = base_url {
        // the address being typed: settings are saved with a delay and may still hold the old one
        cfg.base_url = u;
    } else if cfg.provider != settings::current(&app).ai.provider {
        // a base URL belongs to the selected provider only
        cfg.base_url = String::new();
    }
    blocking(move || ai::list_models(&cfg)).await?
}

#[tauri::command]
pub async fn test_ai(app: AppHandle) -> Result<ai::TestResult, String> {
    let s = settings::current(&app);
    blocking(move || ai::test(&s)).await
}

/// An update found by the background check before the settings window opened.
#[tauri::command]
pub fn pending_update() -> Option<serde_json::Value> {
    updater::found()
}

#[tauri::command]
pub fn get_stats(app: AppHandle) -> crate::stats::Stats {
    crate::stats::get(&app)
}

/// Apps with windows, for the «по программам» list in AI settings.
#[tauri::command]
pub async fn running_apps() -> Result<Vec<crate::apps::App>, String> {
    blocking(crate::apps::running).await
}

/// An app from a dropped or picked file (.app, .exe, .lnk); None when it is not an app.
#[tauri::command]
pub async fn app_from_path(path: String) -> Result<Option<crate::apps::App>, String> {
    blocking(move || crate::apps::from_path(&path)).await
}

/// macOS: pick an app in the system «Choose Application» dialog.
#[tauri::command]
pub async fn choose_app() -> Result<Option<crate::apps::App>, String> {
    blocking(crate::apps::choose).await
}

#[derive(serde::Serialize)]
pub struct BuiltinMode {
    id: &'static str,
    name: &'static str,
    prompt: &'static str,
}

/// Built-in AI modes with their default instructions, so settings can show and reset them.
#[tauri::command]
pub fn ai_builtin_modes() -> Vec<BuiltinMode> {
    ai::BUILTIN
        .iter()
        .map(|&(id, name, prompt)| BuiltinMode { id, name, prompt })
        .collect()
}

#[derive(serde::Serialize)]
pub struct Lang {
    code: &'static str,
    name: &'static str,
}

/// Languages the «Перевести» mode and the spoken command know.
#[tauri::command]
pub fn translate_languages() -> Vec<Lang> {
    ai::LANGS
        .iter()
        .map(|&(code, name, _)| Lang { code, name })
        .collect()
}

#[tauri::command]
pub fn get_history(app: AppHandle, kind: Option<history::Kind>) -> Vec<history::Entry> {
    history::list(&app, kind.unwrap_or_default())
}

#[tauri::command]
pub fn delete_history_item(app: AppHandle, id: u64, kind: Option<history::Kind>) {
    history::delete(&app, kind.unwrap_or_default(), id);
}

#[tauri::command]
pub fn clear_history(app: AppHandle, kind: Option<history::Kind>) {
    history::clear(&app, kind.unwrap_or_default());
}

#[tauri::command]
pub async fn copy_text(text: String) -> Result<(), String> {
    blocking(move || insert::copy_to_clipboard(&text)).await?
}

#[tauri::command]
pub fn open_logs() {
    crate::logging::open_dir();
}

/// Forget recent phrases the AI uses as context.
#[tauri::command]
pub fn clear_ai_context() {
    crate::ai::clear_context();
}

/// The user's answer to «Добавить в словарь?». Accepted pairs are marked as learned.
#[tauri::command]
pub fn answer_suggestion(
    app: AppHandle,
    accept: bool,
    from: String,
    to: String,
) -> Result<(), String> {
    crate::hud::end_suggestion(&app);
    if !accept {
        return Ok(());
    }
    let mut s = settings::current(&app);
    s.dictionary
        .retain(|d| d.from.to_lowercase() != from.to_lowercase());
    s.dictionary.push(crate::settings::DictEntry {
        from,
        to,
        learned: true,
    });
    commit(&app, &s)
}

// ---- meetings ----

#[tauri::command]
pub fn meeting_status() -> crate::meeting::Status {
    crate::meeting::status()
}

#[tauri::command]
pub async fn start_meeting(app: AppHandle) -> Result<crate::meeting::Status, String> {
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || crate::meeting::start(&a))
        .await
        .map_err(|e| e.to_string())??;
    Ok(crate::meeting::status())
}

/// Returns at once: finishing recognition of the last seconds and the summary run in the background.
#[tauri::command]
pub fn stop_meeting(app: AppHandle) {
    std::thread::spawn(move || {
        if let Err(e) = crate::meeting::stop(&app) {
            log::error!("stop meeting: {e}");
        }
    });
}

#[tauri::command]
pub async fn list_meetings(app: AppHandle) -> Vec<crate::meeting::MeetingFile> {
    tauri::async_runtime::spawn_blocking(move || crate::meeting::list(&app))
        .await
        .unwrap_or_default()
}

#[tauri::command]
pub fn meetings_folder(app: AppHandle) -> String {
    crate::meeting::folder(&app).to_string_lossy().into()
}

#[tauri::command]
pub fn open_meeting(app: AppHandle, path: Option<String>) -> Result<(), String> {
    crate::meeting::open(&app, path.as_deref())
}

// ---- AI answer cache ----

#[tauri::command]
pub async fn ai_cache_count() -> usize {
    tauri::async_runtime::spawn_blocking(crate::ai_cache::count)
        .await
        .unwrap_or(0)
}

#[tauri::command]
pub fn clear_ai_cache() {
    crate::ai_cache::clear();
}
