use serde::{Deserialize, Serialize};

/// Paketquelle, aus der ein Paket stammt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Winget,
    Msstore,
    Chocolatey,
    Scoop,
}

impl Source {
    pub const ALL: [Source; 4] = [
        Source::Winget,
        Source::Msstore,
        Source::Chocolatey,
        Source::Scoop,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Source::Winget => "winget",
            Source::Msstore => "msstore",
            Source::Chocolatey => "chocolatey",
            Source::Scoop => "scoop",
        }
    }

    /// Erkennt einen Quellennamen, wie er in winget-Tabellen steht.
    pub fn from_winget_column(value: &str) -> Option<Source> {
        match value.trim().to_ascii_lowercase().as_str() {
            "winget" => Some(Source::Winget),
            "msstore" => Some(Source::Msstore),
            _ => None,
        }
    }
}

/// Suchtreffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Package {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub source: Source,
    /// Warum winget das Paket gefunden hat, z. B. `Moniker: firefox`.
    pub matched: Option<String>,
    /// Website, falls die Quelle sie schon in der Suche liefert (Scoop, Chocolatey).
    #[serde(default)]
    pub homepage: Option<String>,
    /// Icon-URL, falls die Quelle eins kennt (Chocolatey).
    #[serde(default)]
    pub icon: Option<String>,
    /// Downloads insgesamt, falls die Quelle sie kennt (Chocolatey) – Hinweis auf Beliebtheit.
    #[serde(default)]
    pub downloads: Option<u64>,
}

/// Ein installiertes Programm, optional mit verfügbarer neuer Version.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledPackage {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub available: Option<String>,
    /// `None` bei Programmen, die keiner Quelle zugeordnet sind
    /// (z. B. von Hand installiert, aber von winget erkannt).
    pub source: Option<Source>,
}

/// Detailansicht eines Pakets.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageDetails {
    pub id: String,
    pub name: String,
    pub version: Option<String>,
    pub publisher: Option<String>,
    pub publisher_url: Option<String>,
    pub author: Option<String>,
    pub description: Option<String>,
    pub homepage: Option<String>,
    pub license: Option<String>,
    pub license_url: Option<String>,
    pub release_notes_url: Option<String>,
    pub tags: Vec<String>,
}

/// Was mit einem Paket passieren soll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    Install,
    Upgrade,
    Uninstall,
}

/// Ein Prozessaufruf: Programm plus Argumente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandSpec {
    pub program: String,
    pub args: Vec<String>,
}

impl CommandSpec {
    pub fn new(
        program: impl Into<String>,
        args: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            program: program.into(),
            args: args.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CoreError {
    #[error("{0} ist nicht installiert")]
    NotAvailable(&'static str),
    #[error("Prozess konnte nicht gestartet werden: {0}")]
    Spawn(#[from] std::io::Error),
    #[error("{0}")]
    Command(String),
    #[error("Ausgabe konnte nicht gelesen werden: {0}")]
    Parse(String),
}
