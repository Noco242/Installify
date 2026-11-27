mod background;
mod commands;
mod elevation;
mod remote;
mod settings;
mod state;
mod worker;

use appcore::remote::Method;
use settings::ElevationMode;
use state::AppState;
use tauri::{Manager, WindowEvent};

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
    let args: Vec<String> = std::env::args().collect();
    let relaunched = args.iter().any(|a| a == elevation::ELEVATED_FLAG);
    // Aktion per Kommandozeile (z. B. vom Logi-Plugin, wenn Installify nicht lief).
    let startup_action = Method::from_args(&args);
    let background = args.iter().any(|a| a == background::BACKGROUND_FLAG)
        || startup_action.is_some_and(|m| m != Method::Show);
    // Nach "Als Administrator neu starten": warten, bis die alte Instanz weg ist.
    if let Some(pid) = args
        .iter()
        .find_map(|a| a.strip_prefix(elevation::WAIT_PID_PREFIX))
        .and_then(|p| p.parse().ok())
    {
        elevation::wait_for_exit(pid, std::time::Duration::from_secs(10));
    }
    let returning_user = webview_data_exists();

    tauri::Builder::default()
        // Zweiter Start (z. B. über das Startmenü, während Installify im Hintergrund
        // läuft): kein zweites Installify, sondern das vorhandene Fenster zeigen –
        // oder die übergebene Aktion ausführen (`--install-updates` usw.).
        .plugin(tauri_plugin_single_instance::init(
            |app, args, _cwd| match Method::from_args(&args) {
                Some(method) if method != Method::Show => {
                    let app = app.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = remote::perform(&app, method).await;
                    });
                }
                _ => background::show_main(app),
            },
        ))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![background::BACKGROUND_FLAG]),
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(move |app| {
            let config_dir = app.path().app_config_dir()?;
            let state = AppState::new(config_dir.join("settings.json"), elevated, returning_user);

            // "Immer als Administrator": einmal beim Start neu starten – aber nicht
            // beim Autostart, sonst käme bei jeder Anmeldung eine UAC-Abfrage.
            let (always, background_mode) = {
                let s = state.settings.lock().unwrap();
                (s.elevation == ElevationMode::Always, s.background_mode)
            };
            if always && !elevated && !relaunched && !background && elevation::relaunch_elevated() {
                std::process::exit(0);
            }

            if let Some(lang) = state.settings.lock().unwrap().language.clone() {
                *state.ui_language.lock().unwrap() = lang;
            }
            app.manage(state);
            let handle = app.handle().clone();
            background::build_tray(&handle)?;
            background::sync_autostart(&handle, background_mode);
            if !background {
                background::show_main(&handle);
            }

            remote::write_discovery_file(&handle);
            remote::start(handle.clone());

            let worker_handle = handle.clone();
            tauri::async_runtime::spawn(async move {
                worker::redetect_providers(&worker_handle).await;
                // Erst nach der Erkennung der Paketquellen, sonst findet sie nichts.
                if let Some(method) = startup_action.filter(|m| *m != Method::Show) {
                    let app = worker_handle.clone();
                    tauri::async_runtime::spawn(async move {
                        let _ = remote::perform(&app, method).await;
                    });
                }
                worker::run(worker_handle).await;
            });
            tauri::async_runtime::spawn(background::check_loop(handle));
            Ok(())
        })
        // Im Hintergrundmodus versteckt das Schließen nur das Fenster; Beenden
        // geht über das Symbol in der Taskleiste.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let keep = window
                    .app_handle()
                    .state::<AppState>()
                    .settings
                    .lock()
                    .unwrap()
                    .background_mode;
                if keep {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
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
            commands::open_log,
        ])
        .run(tauri::generate_context!())
        .expect("Installify konnte nicht gestartet werden");
}
