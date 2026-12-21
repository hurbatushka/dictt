mod ai;
mod ai_cache;
mod apps;
mod asr;
mod audio;
mod clipboard;
mod commands;
mod dictation;
mod fullscreen;
mod gigaam;
mod history;
mod hotkey;
mod hud;
mod insert;
mod learn;
mod live;
mod logging;
mod meeting;
mod permissions;
mod settings;
mod sound;
mod stats;
mod subtitles;
mod system_audio;
mod tray;
mod updater;
#[cfg(target_os = "windows")]
mod windows_input;

use hotkey::Action;
use settings::SettingsState;
use std::sync::Mutex;
use tauri::{Manager, RunEvent, WindowEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::init();

    let app = tauri::Builder::default()
        // launching dictt again (Finder, Start menu) just brings up the settings window
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_settings(app)
        }))
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(subtitles::plugin())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::list_microphones,
            commands::test_microphone,
            commands::stop_microphone_test,
            commands::set_settings,
            commands::capture_hotkey,
            commands::cancel_hotkey_capture,
            commands::hotkey_from_code,
            commands::get_model_info,
            commands::speech_models,
            commands::answer_suggestion,
            commands::prepare_language,
            commands::recognizers,
            commands::prepare_recognizer,
            commands::remove_recognizer,
            commands::permissions_status,
            commands::open_permission_settings,
            commands::request_accessibility,
            commands::restart_app,
            commands::open_logs,
            commands::clear_ai_context,
            commands::start_dictation,
            commands::stop_dictation,
            commands::cancel_dictation,
            commands::get_last_text,
            commands::check_update,
            commands::install_update,
            commands::set_ai_key,
            commands::has_ai_key,
            commands::list_ai_models,
            commands::test_ai,
            commands::ai_cache_count,
            commands::clear_ai_cache,
            commands::running_apps,
            commands::get_stats,
            commands::pending_update,
            commands::ai_builtin_modes,
            commands::translate_languages,
            commands::app_from_path,
            commands::choose_app,
            commands::get_history,
            commands::delete_history_item,
            commands::clear_history,
            commands::copy_text,
            commands::meeting_status,
            commands::start_meeting,
            commands::stop_meeting,
            commands::list_meetings,
            commands::meetings_folder,
            commands::open_meeting,
            subtitles::subtitles_status,
            subtitles::set_subtitles,
            subtitles::download_subtitles_model,
            subtitles::remove_subtitles_model,
            subtitles::preview_subtitles,
        ])
        .on_window_event(|window, event| {
            if window.label() == "settings"
                && let WindowEvent::CloseRequested { api, .. } = event
            {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(history::load(&handle));
            ai_cache::init(&handle);
            let (s, existed) = settings::load(&handle);
            app.manage(SettingsState(Mutex::new(s.clone())));
            let dictation = dictation::Dictation::new(handle.clone());
            app.manage(dictation.clone());
            // Windows are made here, not by Tauri before setup ("create": false): a page that asked
            // for its settings before they were managed got an error and the settings window stayed blank.
            for w in &app.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(&handle, w)?.build()?;
            }

            #[cfg(target_os = "macos")]
            {
                let policy = if s.show_in_dock {
                    tauri::ActivationPolicy::Regular
                } else {
                    tauri::ActivationPolicy::Accessory
                };
                app.set_activation_policy(policy);
                prompt_accessibility_once(&handle);
            }

            hud::init(&handle);
            tray::init(&handle)?;
            asr::load_async(&handle, s.language.clone());
            hotkey::start(&s, move |action| {
                // hotkey threads only: dictation methods must stay off the main thread
                match action {
                    Action::Start => dictation.start(),
                    Action::Stop => dictation.stop(),
                    Action::Cancel => dictation.cancel(),
                }
            });
            subtitles::apply(&handle, &s.subtitles);
            updater::spawn_background(&handle);
            clipboard::watch(&handle);
            if !existed {
                let _ = settings::save(&handle, &s);
                commands::sync_autostart(&handle, s.launch_at_login);
            }
            // opened by the user: show the window; started at login: stay quietly in the tray
            if !std::env::args().any(|a| a == "--autostart") {
                tray::show_settings(&handle);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|app, event| match event {
        RunEvent::ExitRequested { api, code, .. } if code.is_none() => api.prevent_exit(),
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => tray::show_settings(app),
        // quitting mid-meeting still leaves a finished file (the summary is skipped)
        RunEvent::Exit => {
            subtitles::stop(app);
            let _ = meeting::stop(app);
        }
        _ => {
            let _ = app;
        }
    });
}

#[cfg(target_os = "macos")]
fn prompt_accessibility_once(app: &tauri::AppHandle) {
    let Ok(dir) = app.path().app_config_dir() else {
        return;
    };
    let marker = dir.join(".accessibility-prompted");
    if marker.exists() || permissions::accessibility(false) {
        return;
    }
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(&marker, b"1");
    permissions::accessibility(true);
}
