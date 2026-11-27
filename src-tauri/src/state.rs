use crate::settings::Settings;
use appcore::InstalledPackage;
use appcore::providers::Providers;
use appcore::queue::JobQueue;
use appcore::remote::{Event, JobWatcher};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Mutex;
use tokio::sync::{Notify, RwLock, broadcast, oneshot};

pub struct AppState {
    pub queue: Mutex<JobQueue>,
    /// Weckt den Worker, wenn neue Aufträge da sind.
    pub wake: Notify,
    /// Bricht den gerade laufenden Prozess ab.
    pub cancel: Mutex<Option<oneshot::Sender<()>>>,
    pub providers: RwLock<Providers>,
    pub settings: Mutex<Settings>,
    pub settings_path: PathBuf,
    pub elevated: bool,
    /// Installify lief auf diesem Rechner schon einmal (z. B. eine ältere Version).
    pub returning_user: bool,
    /// Zuletzt gefundene Updates (für das Tray-Menü).
    pub upgrades: Mutex<Vec<InstalledPackage>>,
    /// Bereits gemeldete Updates, damit jede Version nur einmal benachrichtigt.
    pub notified_updates: Mutex<HashSet<String>>,
    /// Sprache der Oberfläche, für Benachrichtigungen.
    pub ui_language: Mutex<String>,
    /// Ereignisse für Fernsteuerungs-Clients (Logi-Plugin, MCP …).
    pub events: broadcast::Sender<Event>,
    /// Erkennt fertige Aufträge zwischen zwei Schnappschüssen der Warteschlange.
    pub watcher: Mutex<JobWatcher>,
}

impl AppState {
    pub fn new(settings_path: PathBuf, elevated: bool, returning_user: bool) -> Self {
        let returning_user = returning_user || settings_path.exists();
        Self {
            queue: Mutex::new(JobQueue::new()),
            wake: Notify::new(),
            cancel: Mutex::new(None),
            providers: RwLock::new(Providers::default()),
            settings: Mutex::new(Settings::load(&settings_path)),
            settings_path,
            elevated,
            returning_user,
            upgrades: Mutex::new(Vec::new()),
            notified_updates: Mutex::new(HashSet::new()),
            ui_language: Mutex::new("de".into()),
            events: broadcast::channel(64).0,
            watcher: Mutex::new(JobWatcher::new()),
        }
    }

    pub fn is_german(&self) -> bool {
        self.ui_language.lock().unwrap().starts_with("de")
    }
}
