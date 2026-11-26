use appcore::Source;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ElevationMode {
    /// Beim Start fragen, ob Installify als Administrator neu starten soll.
    Ask,
    /// Immer als Administrator starten (eine UAC-Abfrage beim Start).
    Always,
    /// Nie nach Adminrechten fragen.
    Never,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// `None` = Systemsprache.
    pub language: Option<String>,
    /// `system`, `light` oder `dark`.
    pub theme: String,
    pub elevation: ElevationMode,
    /// Programm nach der Installation automatisch öffnen.
    pub auto_launch: bool,
    pub notifications: bool,
    /// Quellen, in denen gesucht wird.
    pub sources: Vec<Source>,
    /// Mit Windows im Hintergrund starten; Schließen des Fensters beendet nicht.
    pub background_mode: bool,
    /// Regelmäßig nach Updates suchen und Bescheid geben.
    pub update_check: bool,
    /// Zuletzt gestartete Version, für das "Was ist neu"-Fenster nach Updates.
    pub last_seen_version: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            theme: "system".into(),
            elevation: ElevationMode::Ask,
            auto_launch: false,
            notifications: true,
            sources: Source::ALL.to_vec(),
            background_mode: true,
            update_check: true,
            last_seen_version: None,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, serde_json::to_string_pretty(self)?)
    }
}
