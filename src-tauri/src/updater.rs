//! Updates: check, background polling, download + install + restart.
use crate::{dictation, settings, tray};
use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Update, UpdaterExt};

static PENDING: Mutex<Option<Update>> = Mutex::new(None);
static INSTALLING: AtomicBool = AtomicBool::new(false);
/// The last found update, for a settings window opened after the check.
static FOUND: Mutex<Option<serde_json::Value>> = Mutex::new(None);
/// The version the system notification was shown for: once per version and launch.
static NOTIFIED: Mutex<Option<String>> = Mutex::new(None);

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

fn configured(app: &AppHandle) -> bool {
    let Some(cfg) = app.config().plugins.0.get("updater") else {
        return false;
    };
    let key = cfg
        .get("pubkey")
        .and_then(|v| v.as_str())
        .unwrap_or("REPLACE_ME");
    let endpoints = cfg
        .get("endpoints")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    !key.is_empty()
        && !key.contains("REPLACE_ME")
        && !endpoints.is_empty()
        && endpoints
            .iter()
            .all(|e| e.as_str().is_some_and(|s| !s.contains("OWNER")))
}

fn error(message: impl ToString) -> CheckResult {
    CheckResult {
        status: "error",
        message: Some(message.to_string()),
        ..Default::default()
    }
}

pub async fn check(app: &AppHandle) -> CheckResult {
    if !configured(app) {
        return CheckResult {
            status: "notConfigured",
            ..Default::default()
        };
    }
    let updater = match app.updater() {
        Ok(u) => u,
        Err(e) => return error(e),
    };
    match updater.check().await {
        Ok(Some(update)) => {
            let res = CheckResult {
                status: "available",
                version: Some(update.version.clone()),
                notes: update.body.clone(),
                date: update.date.map(|d| d.date().to_string()),
                message: None,
            };
            *PENDING.lock().unwrap_or_else(|e| e.into_inner()) = Some(update);
            res
        }
        Ok(None) => CheckResult {
            status: "upToDate",
            ..Default::default()
        },
        Err(e) => error(e),
    }
}

fn announce(app: &AppHandle, res: &CheckResult) {
    if res.status == "available" {
        let info = serde_json::json!({
            "status": "available", "version": res.version, "notes": res.notes, "date": res.date,
        });
        *FOUND.lock().unwrap_or_else(|e| e.into_inner()) = Some(info.clone());
        let _ = app.emit("update://available", info);
        tray::set_update(app, res.version.clone());
    }
}

/// The update found earlier, if any.
pub fn found() -> Option<serde_json::Value> {
    FOUND.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// A system notification about a new version, so nobody has to look into «О приложении».
fn notify(app: &AppHandle, res: &CheckResult) {
    use tauri_plugin_notification::NotificationExt;
    let Some(v) = res.version.clone().filter(|_| res.status == "available") else {
        return;
    };
    {
        let mut n = NOTIFIED.lock().unwrap_or_else(|e| e.into_inner());
        if n.as_deref() == Some(v.as_str()) {
            return;
        }
        *n = Some(v.clone());
    }
    let r = app
        .notification()
        .builder()
        .title(format!("Вышел dictt {v}"))
        .body("Установить можно в меню dictt или в окне настроек.")
        .show();
    if let Err(e) = r {
        log::warn!("update notification failed: {e}");
    }
}

/// `check_update` command body: also announces an available update to the UI and tray.
pub async fn check_and_announce(app: &AppHandle) -> CheckResult {
    let res = check(app).await;
    announce(app, &res);
    res
}

pub fn spawn_background(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("dictt-updates".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(30));
            loop {
                if settings::current(&app).auto_update {
                    let res = tauri::async_runtime::block_on(check_and_announce(&app));
                    notify(&app, &res);
                    if res.status == "error" {
                        log::warn!("update check failed: {:?}", res.message);
                    }
                }
                std::thread::sleep(Duration::from_secs(6 * 3600));
            }
        });
}

pub fn install_in_background(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = install(&app).await;
    });
}

pub async fn install(app: &AppHandle) -> Result<(), String> {
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return Ok(());
    }
    let r = do_install(app).await;
    if let Err(e) = &r {
        INSTALLING.store(false, Ordering::SeqCst);
        let _ = app.emit("update://error", serde_json::json!({ "message": e }));
    }
    r
}

async fn do_install(app: &AppHandle) -> Result<(), String> {
    if !configured(app) {
        return Err("Обновления ещё не настроены".into());
    }
    let pending = PENDING.lock().unwrap_or_else(|e| e.into_inner()).take();
    let update = match pending {
        Some(u) => u,
        None => {
            let _ = check(app).await;
            PENDING
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .take()
                .ok_or("Обновление не найдено")?
        }
    };
    // never download in the middle of a dictation
    let d = dictation::get(app);
    while !d.is_idle() {
        tauri::async_runtime::spawn_blocking(|| std::thread::sleep(Duration::from_millis(500)))
            .await
            .map_err(|e| e.to_string())?;
    }
    let mut downloaded: u64 = 0;
    let progress_app = app.clone();
    update
        .download_and_install(
            move |chunk, total| {
                downloaded += chunk as u64;
                let _ = progress_app.emit(
                    "update://progress",
                    serde_json::json!({ "downloaded": downloaded, "total": total }),
                );
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    app.restart();
}
