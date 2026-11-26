//! Befehle, die die Oberfläche aufrufen kann.

use crate::background;
use crate::elevation;
use crate::settings::Settings;
use crate::state::AppState;
use crate::worker;
use appcore::providers::{ProviderInfo, SearchResult};
use appcore::queue::{CancelOutcome, Job, JobRequest};
use appcore::{InstalledPackage, PackageDetails, Source};
use serde::Serialize;
use tauri::{AppHandle, State};

type CmdResult<T> = Result<T, String>;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub elevated: bool,
    pub platform: &'static str,
    pub arch: &'static str,
    pub version: String,
    pub returning_user: bool,
    pub providers: Vec<ProviderInfo>,
}

#[tauri::command]
pub async fn get_environment(app: AppHandle, state: State<'_, AppState>) -> CmdResult<Environment> {
    Ok(Environment {
        elevated: state.elevated,
        platform: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        version: app.package_info().version.to_string(),
        returning_user: state.returning_user,
        providers: state.providers.read().await.info(),
    })
}

#[tauri::command]
pub async fn refresh_providers(app: AppHandle) -> CmdResult<()> {
    worker::redetect_providers(&app).await;
    Ok(())
}

#[tauri::command]
pub async fn search(
    query: String,
    sources: Vec<Source>,
    state: State<'_, AppState>,
) -> CmdResult<SearchResult> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(SearchResult::default());
    }
    if q.len() > 100 {
        return Err("query_too_long".into());
    }
    Ok(state.providers.read().await.search(q, &sources).await)
}

#[tauri::command]
pub async fn package_details(
    id: String,
    source: Source,
    state: State<'_, AppState>,
) -> CmdResult<Option<PackageDetails>> {
    state
        .providers
        .read()
        .await
        .details(&id, source)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn list_installed(state: State<'_, AppState>) -> CmdResult<Vec<InstalledPackage>> {
    Ok(state.providers.read().await.installed(false).await)
}

#[tauri::command]
pub async fn list_upgrades(
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<Vec<InstalledPackage>> {
    let list = state.providers.read().await.installed(true).await;
    background::set_upgrades(&app, list.clone());
    Ok(list)
}

#[tauri::command]
pub fn enqueue(requests: Vec<JobRequest>, app: AppHandle, state: State<'_, AppState>) -> Vec<u64> {
    let ids = {
        let mut q = state.queue.lock().unwrap();
        requests.into_iter().filter_map(|r| q.enqueue(r)).collect()
    };
    state.wake.notify_one();
    worker::emit_jobs(&app);
    ids
}

#[tauri::command]
pub fn get_jobs(state: State<'_, AppState>) -> Vec<Job> {
    state.queue.lock().unwrap().snapshot()
}

#[tauri::command]
pub fn cancel_job(id: u64, app: AppHandle, state: State<'_, AppState>) {
    let outcome = state.queue.lock().unwrap().cancel(id);
    if outcome == CancelOutcome::MustKill
        && let Some(tx) = state.cancel.lock().unwrap().take()
    {
        let _ = tx.send(());
    }
    worker::emit_jobs(&app);
}

#[tauri::command]
pub fn retry_job(id: u64, app: AppHandle, state: State<'_, AppState>) {
    if state.queue.lock().unwrap().retry(id) {
        state.wake.notify_one();
    }
    worker::emit_jobs(&app);
}

#[tauri::command]
pub fn clear_finished(app: AppHandle, state: State<'_, AppState>) {
    state.queue.lock().unwrap().clear_finished();
    worker::emit_jobs(&app);
}

#[tauri::command]
pub async fn find_launch_target(name: String, package_id: String) -> Option<String> {
    worker::find_launch_target(&name, &package_id).await
}

#[tauri::command]
pub async fn launch_app(app_id: String) -> CmdResult<()> {
    worker::launch_app(&app_id).await
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
pub fn save_settings(
    settings: Settings,
    app: AppHandle,
    state: State<'_, AppState>,
) -> CmdResult<()> {
    settings
        .save(&state.settings_path)
        .map_err(|e| e.to_string())?;
    background::sync_autostart(&app, settings.background_mode);
    *state.settings.lock().unwrap() = settings;
    Ok(())
}

#[tauri::command]
pub fn set_ui_language(language: String, app: AppHandle, state: State<'_, AppState>) {
    *state.ui_language.lock().unwrap() = language;
    // Tray-Menü in der neuen Sprache.
    let current = state.upgrades.lock().unwrap().clone();
    background::set_upgrades(&app, current);
}

/// Öffnet ein Installationsprotokoll von winget. Nur Dateien aus dessen
/// Diagnoseordner, damit die Oberfläche keine beliebigen Dateien öffnen kann.
#[tauri::command]
pub fn open_log(path: String) -> CmdResult<()> {
    let p = std::path::Path::new(&path);
    let allowed = path
        .contains(r"\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\DiagOutputDir\")
        && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("log"))
        && !path.contains("..")
        && p.is_file();
    if !allowed {
        return Err("log_not_allowed".into());
    }
    tauri_plugin_opener::open_path(p, None::<&str>).map_err(|e| e.to_string())
}

/// Startet Installify als Administrator neu und beendet diese Instanz.
#[tauri::command]
pub fn relaunch_elevated(app: AppHandle, state: State<'_, AppState>) -> bool {
    if state.queue.lock().unwrap().is_busy() {
        return false;
    }
    if elevation::relaunch_elevated() {
        app.exit(0);
        true
    } else {
        false
    }
}
