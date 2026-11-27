//! Hintergrundmodus: Symbol im Infobereich der Taskleiste, Start mit Windows
//! und eine regelmäßige Update-Prüfung mit Benachrichtigung.

use crate::state::AppState;
use crate::worker;
use appcore::InstalledPackage;
use appcore::queue::JobRequest;
use appcore::{Action, Source};
use std::time::Duration;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_notification::NotificationExt;

/// Start ohne Fenster (Autostart mit Windows).
pub const BACKGROUND_FLAG: &str = "--background";
pub const UPGRADES_EVENT: &str = "upgrades-changed";
/// Eine Hintergrund-Suche nach Updates beginnt (`true`) oder endet (`false`).
pub const CHECKING_EVENT: &str = "upgrades-checking";
const TRAY_ID: &str = "installify";
/// Erste Prüfung kurz nach dem Start, damit die Anmeldung nicht ausgebremst wird.
const FIRST_CHECK: Duration = Duration::from_secs(90);
const CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);

pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn updates_label(count: usize, de: bool) -> String {
    match (count, de) {
        (0, true) => "Keine Updates".into(),
        (0, false) => "No updates".into(),
        (1, true) => "1 Update installieren".into(),
        (1, false) => "Install 1 update".into(),
        (n, true) => format!("{n} Updates installieren"),
        (n, false) => format!("Install {n} updates"),
    }
}

fn tray_menu(app: &AppHandle, count: usize) -> tauri::Result<Menu<Wry>> {
    let de = app.state::<AppState>().is_german();
    let open = MenuItem::with_id(
        app,
        "open",
        if de {
            "Installify öffnen"
        } else {
            "Open Installify"
        },
        true,
        None::<&str>,
    )?;
    let updates = MenuItem::with_id(
        app,
        "updates",
        updates_label(count, de),
        count > 0,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        if de { "Beenden" } else { "Quit" },
        true,
        None::<&str>,
    )?;
    Menu::with_items(app, &[&open, &updates, &separator, &quit])
}

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Installify")
        .menu(&tray_menu(app, 0)?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_main(app),
            "updates" => {
                install_all_updates(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Merkt sich die aktuellen Updates, aktualisiert Tray-Menü und Oberfläche.
pub fn set_upgrades(app: &AppHandle, list: Vec<InstalledPackage>) {
    let count = list.len();
    *app.state::<AppState>().upgrades.lock().unwrap() = list.clone();
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = tray_menu(app, count) {
            let _ = tray.set_menu(Some(menu));
        }
        let de = app.state::<AppState>().is_german();
        let tip = match (count, de) {
            (0, _) => "Installify".to_string(),
            (n, true) => format!("Installify – {n} Updates verfügbar"),
            (n, false) => format!("Installify – {n} updates available"),
        };
        let _ = tray.set_tooltip(Some(tip));
    }
    let _ = app
        .state::<AppState>()
        .events
        .send(appcore::remote::Event::UpdatesChanged { count });
    let _ = app.emit(UPGRADES_EVENT, list);
}

/// Stellt alle bekannten Updates in die Warteschlange; liefert die Zahl der neuen
/// Aufträge (schon wartende Pakete zählen nicht doppelt).
pub fn install_all_updates(app: &AppHandle) -> usize {
    let state = app.state::<AppState>();
    let list = state.upgrades.lock().unwrap().clone();
    let queued = {
        let mut q = state.queue.lock().unwrap();
        list.into_iter()
            .filter_map(|p| {
                q.enqueue(JobRequest {
                    package_id: p.id,
                    name: p.name,
                    source: p.source,
                    action: Action::Upgrade,
                })
            })
            .count()
    };
    state.wake.notify_one();
    worker::emit_jobs(app);
    queued
}

/// Schlüssel eines Updates: Paket plus neue Version – so wird jede neue Version
/// genau einmal gemeldet.
fn update_key(p: &InstalledPackage) -> String {
    format!(
        "{}:{}:{}",
        p.source.map(Source::as_str).unwrap_or("local"),
        p.id,
        p.available.as_deref().unwrap_or("")
    )
}

/// Sucht nach Updates; meldet neue per Benachrichtigung.
pub async fn check_now(app: &AppHandle) {
    let state = app.state::<AppState>();
    // Damit die Oberfläche auch Suchen aus Tray oder Fernsteuerung anzeigt.
    let _ = app.emit(CHECKING_EVENT, true);
    let list = state.providers.read().await.installed(true).await;
    let _ = app.emit(CHECKING_EVENT, false);
    let fresh: Vec<&InstalledPackage> = {
        let mut seen = state.notified_updates.lock().unwrap();
        list.iter().filter(|p| seen.insert(update_key(p))).collect()
    };
    let notify = state.settings.lock().unwrap().notifications;
    if notify && !fresh.is_empty() {
        let de = state.is_german();
        let names: Vec<&str> = fresh.iter().take(3).map(|p| p.name.as_str()).collect();
        let more = fresh.len().saturating_sub(3);
        let mut body = names.join(", ");
        if more > 0 {
            body.push_str(&if de {
                format!(" und {more} weitere")
            } else {
                format!(" and {more} more")
            });
        }
        body.push_str(if de {
            ". Installieren über das Installify-Symbol in der Taskleiste."
        } else {
            ". Install them from the Installify icon in the taskbar."
        });
        let title = match (list.len(), de) {
            (1, true) => "1 Update verfügbar".to_string(),
            (1, false) => "1 update available".to_string(),
            (n, true) => format!("{n} Updates verfügbar"),
            (n, false) => format!("{n} updates available"),
        };
        let _ = app.notification().builder().title(title).body(body).show();
    }
    set_upgrades(app, list);
}

/// Prüft kurz nach dem Start und danach alle paar Stunden.
pub async fn check_loop(app: AppHandle) {
    tokio::time::sleep(FIRST_CHECK).await;
    loop {
        let enabled = app
            .state::<AppState>()
            .settings
            .lock()
            .unwrap()
            .update_check;
        if enabled {
            check_now(&app).await;
        }
        tokio::time::sleep(CHECK_EVERY).await;
    }
}

/// Trägt Installify in den Autostart ein oder entfernt es. In Entwicklungs-Builds
/// nie – sonst startet Windows künftig die Debug-Exe.
pub fn sync_autostart(app: &AppHandle, enabled: bool) {
    if cfg!(debug_assertions) {
        return;
    }
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    let is_on = launcher.is_enabled().unwrap_or(false);
    let _ = match (enabled, is_on) {
        (true, false) => launcher.enable(),
        (false, true) => launcher.disable(),
        _ => Ok(()),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_count_updates() {
        assert_eq!(updates_label(0, true), "Keine Updates");
        assert_eq!(updates_label(1, true), "1 Update installieren");
        assert_eq!(updates_label(5, false), "Install 5 updates");
    }

    #[test]
    fn new_version_gives_new_key() {
        let mut p = InstalledPackage {
            id: "Git.Git".into(),
            name: "Git".into(),
            version: Some("2.45".into()),
            available: Some("2.46".into()),
            source: Some(Source::Winget),
        };
        let a = update_key(&p);
        p.available = Some("2.47".into());
        assert_ne!(a, update_key(&p));
    }
}
