mod commands;
mod elevation;
mod settings;
mod state;
mod worker;

use settings::ElevationMode;
use state::AppState;
use tauri::Manager;

/// Hat die Oberfläche schon einmal Daten angelegt? Dann lief Installify hier schon
/// (wichtig für "Was ist neu" nach einem Update). Muss vor dem Fenster geprüft werden.
fn webview_data_exists() -> bool {
    std::env::var_os("LOCALAPPDATA").is_some_and(|dir| {
        std::path::Path::new(&dir)
            .join("de.noahbeck.installify")
            .join("EBWebView")
            .exists()
    })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let elevated = elevation::is_elevated();
    let relaunched = std::env::args().any(|a| a == elevation::ELEVATED_FLAG);
    let returning_user = webview_data_exists();

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            let config_dir = app.path().app_config_dir()?;
            let state = AppState::new(config_dir.join("settings.json"), elevated, returning_user);

            // "Immer als Administrator": einmal beim Start neu starten.
            let always = state.settings.lock().unwrap().elevation == ElevationMode::Always;
            if always && !elevated && !relaunched && elevation::relaunch_elevated() {
                std::process::exit(0);
            }

            app.manage(state);
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                worker::redetect_providers(&handle).await;
                worker::run(handle).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_environment,
            commands::refresh_providers,
            commands::search,
            commands::package_details,
            commands::list_installed,
            commands::list_upgrades,
            commands::enqueue,
            commands::get_jobs,
            commands::cancel_job,
            commands::retry_job,
            commands::clear_finished,
            commands::find_launch_target,
            commands::launch_app,
            commands::get_settings,
            commands::save_settings,
            commands::set_ui_language,
            commands::relaunch_elevated,
        ])
        .run(tauri::generate_context!())
        .expect("Installify konnte nicht gestartet werden");
}
