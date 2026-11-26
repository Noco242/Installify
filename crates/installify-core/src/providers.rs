//! Bündelt alle Paketquellen: Was ist installiert, wo wird gesucht, welcher
//! Befehl führt einen Auftrag aus.

use crate::exec::{self, Output};
use crate::model::*;
use crate::{choco, scoop, winget};
use serde::Serialize;
use std::path::PathBuf;
use std::time::Duration;

const QUERY_TIMEOUT: Duration = Duration::from_secs(90);
const SEARCH_COUNT: u32 = 50;
const API_TIMEOUT: Duration = Duration::from_secs(8);

#[derive(Debug, Clone, Default)]
pub struct Providers {
    pub winget: bool,
    pub choco: Option<PathBuf>,
    pub scoop: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub source: Source,
    pub available: bool,
    /// Installationen brauchen fast immer Adminrechte.
    pub needs_admin: bool,
    /// Empfohlene, aber fehlende Scoop-Buckets (z. B. "extras").
    pub missing_buckets: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceError {
    pub source: Source,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub packages: Vec<Package>,
    pub errors: Vec<SourceError>,
}

fn path_str(p: &Option<PathBuf>) -> Option<String> {
    p.as_ref().map(|p| p.to_string_lossy().into_owned())
}

async fn query(spec: CommandSpec) -> Result<Output, CoreError> {
    exec::run(&spec, QUERY_TIMEOUT).await
}

impl Providers {
    /// Ermittelt, welche Paketmanager auf diesem Rechner vorhanden sind.
    pub async fn detect() -> Self {
        let winget = exec::run(
            &CommandSpec::new(winget::PROGRAM, ["--version"]),
            Duration::from_secs(15),
        )
        .await
        .is_ok_and(|o| o.code == 0);
        Self {
            winget,
            choco: choco::find_program(std::env::var("ChocolateyInstall").ok().as_deref()),
            scoop: scoop::find_script(
                std::env::var("USERPROFILE").ok().as_deref(),
                std::env::var("SCOOP").ok().as_deref(),
            ),
        }
    }

    pub fn is_available(&self, source: Source) -> bool {
        match source {
            Source::Winget | Source::Msstore => self.winget,
            Source::Chocolatey => self.choco.is_some(),
            Source::Scoop => self.scoop.is_some(),
        }
    }

    pub fn info(&self) -> Vec<ProviderInfo> {
        Source::ALL
            .iter()
            .map(|&source| ProviderInfo {
                source,
                available: self.is_available(source),
                needs_admin: source == Source::Chocolatey,
                missing_buckets: if source == Source::Scoop {
                    self.missing_buckets()
                } else {
                    Vec::new()
                },
            })
            .collect()
    }

    /// Scoop-Verzeichnis, falls Scoop eingerichtet ist.
    pub fn scoop_root(&self) -> Option<PathBuf> {
        self.scoop.as_deref().and_then(scoop::root_from_script)
    }

    fn missing_buckets(&self) -> Vec<String> {
        let Some(root) = self.scoop_root() else {
            return Vec::new();
        };
        let have = scoop::buckets(&root);
        scoop::WANTED_BUCKETS
            .iter()
            .filter(|w| !have.iter().any(|h| h == *w))
            .map(|w| w.to_string())
            .collect()
    }

    async fn search_one(&self, source: Source, q: &str) -> Result<Vec<Package>, CoreError> {
        Ok(match source {
            Source::Winget | Source::Msstore => {
                let out = query(winget::search_cmd(q, source, SEARCH_COUNT)).await?;
                winget::parse_search(&out.stdout, source)
            }
            Source::Chocolatey => {
                let p = path_str(&self.choco).ok_or(CoreError::NotAvailable("Chocolatey"))?;
                // Erst die schnelle Web-API, bei Problemen das langsame choco.exe.
                match exec::run(&choco::api_search_cmd(q, 30), API_TIMEOUT).await {
                    Ok(o) if o.code == 0 && o.stdout.contains("<feed") => {
                        choco::parse_api_search(&o.stdout)
                    }
                    _ => choco::parse_search(
                        &query(choco::search_cmd(&p, q, SEARCH_COUNT)).await?.stdout,
                    ),
                }
            }
            Source::Scoop => {
                let root = self.scoop_root().ok_or(CoreError::NotAvailable("Scoop"))?;
                let q = q.to_string();
                tokio::task::spawn_blocking(move || scoop::local_search(&root, &q, 30))
                    .await
                    .map_err(|e| CoreError::Command(e.to_string()))?
            }
        })
    }

    /// Sucht parallel in allen gewünschten Quellen.
    pub async fn search(&self, q: &str, sources: &[Source]) -> SearchResult {
        let wanted: Vec<Source> = sources
            .iter()
            .copied()
            .filter(|s| self.is_available(*s))
            .collect();
        let futures = wanted
            .iter()
            .map(|&s| async move { (s, self.search_one(s, q).await) });
        let mut result = SearchResult::default();
        for (source, r) in join_all(futures).await {
            match r {
                Ok(mut p) => result.packages.append(&mut p),
                Err(e) => result.errors.push(SourceError {
                    source,
                    message: e.to_string(),
                }),
            }
        }
        result
    }

    pub async fn details(
        &self,
        id: &str,
        source: Source,
    ) -> Result<Option<PackageDetails>, CoreError> {
        Ok(match source {
            Source::Winget | Source::Msstore => {
                winget::parse_show(&query(winget::show_cmd(id, source)).await?.stdout, id)
            }
            Source::Chocolatey => {
                let p = path_str(&self.choco).ok_or(CoreError::NotAvailable("Chocolatey"))?;
                choco::parse_info(&query(choco::info_cmd(&p, id)).await?.stdout, id)
            }
            Source::Scoop => {
                let p = path_str(&self.scoop).ok_or(CoreError::NotAvailable("Scoop"))?;
                scoop::parse_info(&query(scoop::info_cmd(&p, id)).await?.stdout, id)
            }
        })
    }

    /// Alle installierten Programme. `upgrades_only` liefert nur die mit Update.
    pub async fn installed(&self, upgrades_only: bool) -> Vec<InstalledPackage> {
        let winget = async {
            if !self.winget {
                return Vec::new();
            }
            let cmd = if upgrades_only {
                winget::upgrades_cmd()
            } else {
                winget::list_cmd()
            };
            query(cmd)
                .await
                .map(|o| winget::parse_installed(&o.stdout))
                .unwrap_or_default()
        };
        let choco = async {
            let Some(p) = path_str(&self.choco) else {
                return Vec::new();
            };
            if upgrades_only {
                query(choco::outdated_cmd(&p))
                    .await
                    .map(|o| choco::parse_outdated(&o.stdout))
            } else {
                query(choco::list_cmd(&p))
                    .await
                    .map(|o| choco::parse_list(&o.stdout))
            }
            .unwrap_or_default()
        };
        let scoop = async {
            let Some(p) = path_str(&self.scoop) else {
                return Vec::new();
            };
            if upgrades_only {
                query(scoop::status_cmd(&p))
                    .await
                    .map(|o| scoop::parse_status(&o.stdout))
            } else {
                query(scoop::list_cmd(&p))
                    .await
                    .map(|o| scoop::parse_list(&o.stdout))
            }
            .unwrap_or_default()
        };
        let (mut a, b, c) = tokio::join!(winget, choco, scoop);
        a.extend(b);
        a.extend(c);
        if upgrades_only {
            a.retain(|p| p.available.is_some());
        }
        a.sort_by_key(|p| p.name.to_lowercase());
        a
    }

    /// Befehl für einen Auftrag. `source = None` heißt: Programm ohne Quelle,
    /// das winget trotzdem verwalten kann (nur Deinstallieren).
    pub fn action_cmd(
        &self,
        action: Action,
        id: &str,
        source: Option<Source>,
    ) -> Result<CommandSpec, CoreError> {
        match source {
            None | Some(Source::Winget) | Some(Source::Msstore) => {
                if !self.winget {
                    return Err(CoreError::NotAvailable("winget"));
                }
                Ok(winget::action_cmd(action, id, source))
            }
            Some(Source::Chocolatey) => {
                let p = path_str(&self.choco).ok_or(CoreError::NotAvailable("Chocolatey"))?;
                Ok(choco::action_cmd(&p, action, id))
            }
            Some(Source::Scoop) => {
                let p = path_str(&self.scoop).ok_or(CoreError::NotAvailable("Scoop"))?;
                Ok(scoop::action_cmd(&p, action, id))
            }
        }
    }
}

/// Einfaches `join_all`, damit keine weitere Abhängigkeit nötig ist.
async fn join_all<F: std::future::Future>(futures: impl IntoIterator<Item = F>) -> Vec<F::Output> {
    let handles: Vec<_> = futures.into_iter().map(Box::pin).collect();
    let mut out = Vec::with_capacity(handles.len());
    // Alle gleichzeitig laufen lassen: erst alle starten, dann nacheinander einsammeln.
    let mut pending: Vec<_> = handles.into_iter().map(Some).collect();
    std::future::poll_fn(|cx| {
        let mut done = true;
        for slot in pending.iter_mut() {
            if let Some(f) = slot {
                match f.as_mut().poll(cx) {
                    std::task::Poll::Ready(v) => {
                        out.push(v);
                        *slot = None;
                    }
                    std::task::Poll::Pending => done = false,
                }
            }
        }
        if done {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    })
    .await;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none() -> Providers {
        Providers::default()
    }

    #[test]
    fn availability_follows_detection() {
        let p = Providers {
            winget: true,
            choco: None,
            scoop: Some(PathBuf::from("scoop.ps1")),
        };
        assert!(p.is_available(Source::Msstore));
        assert!(!p.is_available(Source::Chocolatey));
        assert!(p.is_available(Source::Scoop));
        let info = p.info();
        assert_eq!(info.len(), 4);
        assert!(
            info.iter()
                .find(|i| i.source == Source::Chocolatey)
                .unwrap()
                .needs_admin
        );
    }

    #[test]
    fn action_cmd_needs_tool() {
        assert!(matches!(
            none().action_cmd(Action::Install, "git", Some(Source::Chocolatey)),
            Err(CoreError::NotAvailable("Chocolatey"))
        ));
        assert!(
            none()
                .action_cmd(Action::Install, "git", Some(Source::Winget))
                .is_err()
        );
    }

    #[tokio::test]
    async fn search_skips_unavailable_sources() {
        let r = none().search("git", &Source::ALL).await;
        assert!(r.packages.is_empty());
        assert!(r.errors.is_empty());
    }

    #[tokio::test]
    async fn join_all_runs_concurrently() {
        let start = std::time::Instant::now();
        let futs = (0..3).map(|i| async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            i
        });
        let mut r = join_all(futs).await;
        r.sort();
        assert_eq!(r, vec![0, 1, 2]);
        assert!(start.elapsed() < Duration::from_millis(500));
    }
}
