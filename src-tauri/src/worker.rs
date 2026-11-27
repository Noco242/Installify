//! Arbeitet die Warteschlange im Hintergrund ab – ein Auftrag nach dem anderen.

use crate::state::AppState;
use appcore::exec;
use appcore::launch;
use appcore::progress::{parse_progress, status_text};
use appcore::queue::Job;
use appcore::{Action, CommandSpec, Source, choco, scoop, winget};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use tokio::sync::oneshot;

pub const JOBS_EVENT: &str = "jobs-changed";
pub const PROVIDERS_EVENT: &str = "providers-changed";

/// Paket, mit dem sich Chocolatey selbst über winget installieren lässt.
pub const CHOCOLATEY_PACKAGE: &str = "Chocolatey.Chocolatey";
/// Pseudo-Paket, das Scoop selbst einrichtet.
pub const SCOOP_BOOTSTRAP: &str = "scoop";
/// Pseudo-Paket, das bei Scoop git und den Bucket "extras" einrichtet.
pub const SCOOP_BUCKETS: &str = "scoop-buckets";

pub fn emit_jobs(app: &AppHandle) {
    let state = app.state::<AppState>();
    let jobs = state.queue.lock().unwrap().snapshot();
    for event in state.watcher.lock().unwrap().update(&jobs) {
        // Fehler heißt nur: gerade kein Client verbunden.
        let _ = state.events.send(event);
    }
    let _ = app.emit(JOBS_EVENT, jobs);
}

async fn command_for(state: &AppState, job: &Job) -> Result<CommandSpec, String> {
    let providers = state.providers.read().await;
    if job.source == Some(Source::Scoop)
        && job.package_id == SCOOP_BOOTSTRAP
        && job.action == Action::Install
        && !providers.is_available(Source::Scoop)
    {
        return Ok(scoop::bootstrap_cmd(state.elevated));
    }
    if job.source == Some(Source::Scoop) && job.package_id == SCOOP_BUCKETS {
        let script = providers
            .scoop
            .as_ref()
            .ok_or_else(|| "Scoop ist nicht installiert".to_string())?;
        return Ok(scoop::add_buckets_cmd(&script.to_string_lossy()));
    }
    providers
        .action_cmd(job.action, &job.package_id, job.source)
        .map_err(|e| e.to_string())
}

/// Übersetzt Exit-Code und Ausgabe in einen Fehlerschlüssel für die Oberfläche
/// (`code:<schlüssel>`) oder die letzte aussagekräftige Ausgabezeile.
fn error_message(job: &Job, code: i32, tail: &[String], elevated: bool) -> String {
    let text = tail.join("\n");
    if job.source == Some(Source::Chocolatey) && choco::needs_elevation(&text) && !elevated {
        return "code:admin_required".into();
    }
    let uses_winget = matches!(job.source, None | Some(Source::Winget | Source::Msstore));
    if uses_winget
        && let Some(key) =
            winget::describe_exit_code(code).or_else(|| winget::classify_failure(&text))
    {
        // Zweite Zeile: Protokoll, das die Oberfläche öffnen kann.
        return match winget::log_path(&text) {
            Some(log) => format!("code:{key}\nlog:{log}"),
            None => format!("code:{key}"),
        };
    }
    let last = winget::summarize_error(&text).unwrap_or_default();
    format!("{last} (Exit-Code 0x{:08X})", code as u32)
}

fn is_success(job: &Job, code: i32) -> bool {
    match job.source {
        None | Some(Source::Winget | Source::Msstore) => winget::is_success(code),
        // Chocolatey: 3010 = Neustart erforderlich, aber erfolgreich.
        Some(Source::Chocolatey) => code == 0 || code == 3010 || code == 1641,
        Some(Source::Scoop) => code == 0,
    }
}

/// Sucht den Startmenü-Eintrag zum Paket.
pub async fn find_launch_target(name: &str, package_id: &str) -> Option<String> {
    let out = exec::run(&launch::list_cmd(), Duration::from_secs(30))
        .await
        .ok()?;
    let apps = launch::parse_start_apps(&out.stdout);
    launch::best_match(&apps, name, package_id).map(|a| a.app_id.clone())
}

pub async fn launch_app(app_id: &str) -> Result<(), String> {
    exec::run(&launch::launch_cmd(app_id), Duration::from_secs(15))
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn notify(app: &AppHandle, job: &Job, ok: bool) {
    let state = app.state::<AppState>();
    if !state.settings.lock().unwrap().notifications {
        return;
    }
    let de = state.is_german();
    let (title, body) = match (ok, job.action, de) {
        (true, Action::Install, true) => (
            "Installation abgeschlossen",
            format!("{} wurde installiert.", job.name),
        ),
        (true, Action::Install, false) => (
            "Installation complete",
            format!("{} has been installed.", job.name),
        ),
        (true, Action::Upgrade, true) => (
            "Update abgeschlossen",
            format!("{} ist jetzt aktuell.", job.name),
        ),
        (true, Action::Upgrade, false) => (
            "Update complete",
            format!("{} is now up to date.", job.name),
        ),
        (true, Action::Uninstall, true) => {
            ("Deinstalliert", format!("{} wurde entfernt.", job.name))
        }
        (true, Action::Uninstall, false) => {
            ("Uninstalled", format!("{} has been removed.", job.name))
        }
        (false, _, true) => (
            "Fehlgeschlagen",
            format!("{} konnte nicht verarbeitet werden.", job.name),
        ),
        (false, _, false) => ("Failed", format!("{} could not be processed.", job.name)),
    };
    let _ = app.notification().builder().title(title).body(body).show();
}

async fn run_job(app: &AppHandle, job: Job) {
    let state = app.state::<AppState>();
    let cmd = match command_for(&state, &job).await {
        Ok(c) => c,
        Err(e) => {
            state.queue.lock().unwrap().fail(job.id, e);
            emit_jobs(app);
            notify(app, &job, false);
            return;
        }
    };

    let (tx, rx) = oneshot::channel();
    *state.cancel.lock().unwrap() = Some(tx);

    let id = job.id;
    let app_for_lines = app.clone();
    let result = exec::run_streaming(
        &cmd,
        move |line| {
            let st = app_for_lines.state::<AppState>();
            let changed =
                st.queue
                    .lock()
                    .unwrap()
                    .set_progress(id, parse_progress(line), status_text(line));
            if changed {
                emit_jobs(&app_for_lines);
            }
        },
        rx,
    )
    .await;
    state.cancel.lock().unwrap().take();

    match result {
        Ok(r) => match r.code {
            None => state.queue.lock().unwrap().mark_cancelled(id),
            Some(code) if is_success(&job, code) => {
                let target = if job.action == Action::Uninstall {
                    None
                } else {
                    find_launch_target(&job.name, &job.package_id).await
                };
                state.queue.lock().unwrap().succeed(id, target.clone());
                emit_jobs(app);
                notify(app, &job, true);
                let auto = state.settings.lock().unwrap().auto_launch;
                if auto
                    && job.action == Action::Install
                    && let Some(t) = target
                {
                    let _ = launch_app(&t).await;
                }
                if [CHOCOLATEY_PACKAGE, SCOOP_BOOTSTRAP, SCOOP_BUCKETS]
                    .contains(&job.package_id.as_str())
                {
                    redetect_providers(app).await;
                }
            }
            Some(code) => {
                let msg = error_message(&job, code, &r.tail, state.elevated);
                state.queue.lock().unwrap().fail(id, msg);
                notify(app, &job, false);
            }
        },
        Err(e) => {
            state.queue.lock().unwrap().fail(id, e.to_string());
            notify(app, &job, false);
        }
    }
    emit_jobs(app);
}

pub async fn redetect_providers(app: &AppHandle) {
    let state = app.state::<AppState>();
    let detected = appcore::providers::Providers::detect().await;
    let info = detected.info();
    *state.providers.write().await = detected;
    let _ = app.emit(PROVIDERS_EVENT, info);
}

/// Endlosschleife des Workers.
pub async fn run(app: AppHandle) {
    loop {
        let next = {
            let state = app.state::<AppState>();

            state.queue.lock().unwrap().start_next()
        };
        match next {
            Some(job) => {
                emit_jobs(&app);
                run_job(&app, job).await;
            }
            None => app.state::<AppState>().wake.notified().await,
        }
    }
}
