//! Scoop: läuft über PowerShell. Damit die Ausgabe robust lesbar ist, werden
//! Scoops PowerShell-Objekte als JSON hinter einer Markierung ausgegeben.

use crate::model::*;
use crate::text::non_empty;
use serde_json::Value;
use std::path::{Path, PathBuf};

pub const MARKER: &str = "@@INSTALLIFY_JSON@@";

/// Pfad zu `scoop.ps1` im Profil des Benutzers.
pub fn find_script(user_profile: Option<&str>, scoop_env: Option<&str>) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dir) = scoop_env {
        candidates.push(Path::new(dir).join("shims").join("scoop.ps1"));
    }
    if let Some(home) = user_profile {
        candidates.push(
            Path::new(home)
                .join("scoop")
                .join("shims")
                .join("scoop.ps1"),
        );
    }
    candidates.into_iter().find(|p| p.exists())
}

/// PowerShell-Zeichenkette in einfachen Anführungszeichen.
pub fn ps_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

const PRELUDE: &str =
    "$ProgressPreference='SilentlyContinue'; [Console]::OutputEncoding=[Text.Encoding]::UTF8; ";

fn powershell(script: String) -> CommandSpec {
    CommandSpec::new(
        "powershell.exe",
        [
            "-NoProfile".to_string(),
            "-NonInteractive".to_string(),
            "-ExecutionPolicy".to_string(),
            "Bypass".to_string(),
            "-Command".to_string(),
            format!("{PRELUDE}{script}"),
        ],
    )
}

/// Führt einen Scoop-Befehl aus und gibt das Ergebnis als JSON aus.
fn json_cmd(scoop: &str, args: &str) -> CommandSpec {
    powershell(format!(
        "$r = @(& {} {args}); '{MARKER}' + (ConvertTo-Json -InputObject $r -Compress -Depth 4)",
        ps_quote(scoop)
    ))
}

pub fn search_cmd(scoop: &str, query: &str) -> CommandSpec {
    json_cmd(scoop, &format!("search {}", ps_quote(query)))
}

pub fn list_cmd(scoop: &str) -> CommandSpec {
    json_cmd(scoop, "list")
}

pub fn status_cmd(scoop: &str) -> CommandSpec {
    powershell(format!(
        "& {q} update *> $null; $r = @(& {q} status); '{MARKER}' + (ConvertTo-Json -InputObject $r -Compress -Depth 4)",
        q = ps_quote(scoop)
    ))
}

pub fn info_cmd(scoop: &str, id: &str) -> CommandSpec {
    json_cmd(scoop, &format!("info {}", ps_quote(id)))
}

pub fn action_cmd(scoop: &str, action: Action, id: &str) -> CommandSpec {
    let verb = match action {
        Action::Install => "install",
        Action::Upgrade => "update",
        Action::Uninstall => "uninstall",
    };
    powershell(format!("& {} {verb} {}", ps_quote(scoop), ps_quote(id)))
}

/// Buckets, die Installify einrichtet: "main" bringt Scoop mit, in "extras"
/// liegen die meisten Programme mit Oberfläche (Discord, VLC, Firefox …).
pub const WANTED_BUCKETS: [&str; 2] = ["main", "extras"];

/// Installiert Scoop selbst mit dem offiziellen Installationsskript und richtet
/// danach git und den Bucket "extras" ein.
/// Als Administrator verweigert das Skript ohne `-RunAsAdmin` den Dienst.
pub fn bootstrap_cmd(elevated: bool) -> CommandSpec {
    let admin = if elevated { " -RunAsAdmin" } else { "" };
    powershell(format!(
        "$f = Join-Path $env:TEMP 'installify-scoop-setup.ps1'; Invoke-RestMethod -Uri 'https://get.scoop.sh' -OutFile $f; & $f{admin}; Remove-Item $f -ErrorAction SilentlyContinue; \
         $root = if ($env:SCOOP) {{ $env:SCOOP }} else {{ Join-Path $env:USERPROFILE 'scoop' }}; $s = Join-Path $root 'shims\\scoop.ps1'; {}",
        add_buckets_script()
    ))
}

/// Richtet git und den Bucket "extras" ein. Erwartet den Pfad zu scoop.ps1 in `$s`.
fn add_buckets_script() -> &'static str {
    // Die Shims stehen nach einer frischen Installation noch nicht im PATH dieses
    // Prozesses; "scoop bucket add" braucht aber git.
    "$env:PATH = (Split-Path $s) + ';' + $env:PATH; \
     if (-not (Get-Command git -ErrorAction SilentlyContinue)) { & $s install git; if ($LASTEXITCODE) { exit $LASTEXITCODE } }; \
     & $s bucket add extras"
}

/// Fügt einer bestehenden Scoop-Installation den Bucket "extras" hinzu.
pub fn add_buckets_cmd(scoop: &str) -> CommandSpec {
    powershell(format!(
        "$s = {}; {}",
        ps_quote(scoop),
        add_buckets_script()
    ))
}

/// Scoop-Verzeichnis aus dem Pfad zu `shims\scoop.ps1`.
pub fn root_from_script(script: &Path) -> Option<PathBuf> {
    Some(script.parent()?.parent()?.to_path_buf())
}

/// Eingerichtete Buckets (Ordner unter `buckets`), alphabetisch.
pub fn buckets(root: &Path) -> Vec<String> {
    let Ok(dir) = std::fs::read_dir(root.join("buckets")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = dir
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Durchsucht die Manifeste der Buckets direkt auf der Festplatte. Das tut
/// `scoop search` auch – nur ohne PowerShell und Scoop zu starten
/// (Millisekunden statt Sekunden).
pub fn local_search(root: &Path, query: &str, limit: usize) -> Vec<Package> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let order = |b: &str| WANTED_BUCKETS.iter().position(|w| *w == b).unwrap_or(9);
    let mut hits: Vec<(u8, usize, String, PathBuf)> = Vec::new();
    for bucket in buckets(root) {
        let base = root.join("buckets").join(&bucket);
        let dir = if base.join("bucket").is_dir() {
            base.join("bucket")
        } else {
            base
        };
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            let path = e.path();
            if path.extension().and_then(|x| x.to_str()) != Some("json") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|x| x.to_str()) else {
                continue;
            };
            let lower = name.to_lowercase();
            let rank = if lower == q {
                0
            } else if lower.starts_with(&q) {
                1
            } else if lower.contains(&q) {
                2
            } else {
                continue;
            };
            hits.push((rank, order(&bucket), format!("{bucket}/{name}"), path));
        }
    }
    hits.sort_by(|a, b| (a.0, a.1, a.2.len(), &a.2).cmp(&(b.0, b.1, b.2.len(), &b.2)));
    hits.truncate(limit);
    hits.into_iter()
        .map(|(_, _, id, path)| {
            let manifest: Value = std::fs::read_to_string(&path)
                .ok()
                .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
                .unwrap_or(Value::Null);
            Package {
                name: id.rsplit('/').next().unwrap_or(&id).to_string(),
                version: field(&manifest, &["version"]),
                source: Source::Scoop,
                matched: None,
                homepage: field(&manifest, &["homepage"]),
                icon: None,
                downloads: None,
                id,
            }
        })
        .collect()
}

/// Holt das JSON-Array hinter der Markierung.
pub fn extract_json(raw: &str) -> Vec<Value> {
    let Some(pos) = raw.rfind(MARKER) else {
        return Vec::new();
    };
    let json = raw[pos + MARKER.len()..]
        .lines()
        .next()
        .unwrap_or("")
        .trim();
    match serde_json::from_str::<Value>(json) {
        Ok(Value::Array(items)) => items,
        Ok(Value::Object(o)) => vec![Value::Object(o)],
        _ => Vec::new(),
    }
}

fn field(v: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| match v.get(*k) {
        Some(Value::String(s)) => non_empty(s),
        Some(Value::Number(n)) => Some(n.to_string()),
        _ => None,
    })
}

pub fn parse_search(raw: &str) -> Vec<Package> {
    extract_json(raw)
        .iter()
        .filter_map(|v| {
            let name = field(v, &["Name"])?;
            let bucket = field(v, &["Source"]);
            Some(Package {
                id: match &bucket {
                    Some(b) => format!("{b}/{name}"),
                    None => name.clone(),
                },
                name,
                version: field(v, &["Version"]),
                source: Source::Scoop,
                matched: field(v, &["Binaries"]),
                homepage: None,
                icon: None,
                downloads: None,
            })
        })
        .collect()
}

pub fn parse_list(raw: &str) -> Vec<InstalledPackage> {
    extract_json(raw)
        .iter()
        .filter_map(|v| {
            let name = field(v, &["Name"])?;
            Some(InstalledPackage {
                id: name.clone(),
                name,
                version: field(v, &["Version"]),
                available: None,
                source: Some(Source::Scoop),
            })
        })
        .collect()
}

pub fn parse_status(raw: &str) -> Vec<InstalledPackage> {
    extract_json(raw)
        .iter()
        .filter_map(|v| {
            let name = field(v, &["Name"])?;
            let available = field(v, &["Latest Version"])?;
            Some(InstalledPackage {
                id: name.clone(),
                name,
                version: field(v, &["Installed Version"]),
                available: Some(available),
                source: Some(Source::Scoop),
            })
        })
        .collect()
}

pub fn parse_info(raw: &str, id: &str) -> Option<PackageDetails> {
    let items = extract_json(raw);
    let v = items.first()?;
    Some(PackageDetails {
        id: id.to_string(),
        name: field(v, &["Name"]).unwrap_or_else(|| id.to_string()),
        version: field(v, &["Version"]),
        description: field(v, &["Description"]),
        homepage: field(v, &["Website"]),
        license: field(v, &["License"]),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_for_powershell() {
        assert_eq!(ps_quote("it's"), "'it''s'");
    }

    #[test]
    fn query_cannot_break_out_of_quotes() {
        let c = search_cmd(
            r"C:\scoop\shims\scoop.ps1",
            "x'; Remove-Item C:\\ -Recurse; '",
        );
        let script = c.args.last().unwrap();
        assert!(script.contains("'x''; Remove-Item C:\\ -Recurse; '''"));
    }

    #[test]
    fn parses_search_json() {
        let raw = format!(
            "WARN  something\n{MARKER}[{{\"Name\":\"git\",\"Version\":\"2.47.1\",\"Source\":\"main\",\"Binaries\":\"\"}},{{\"Name\":\"gitui\",\"Version\":\"0.26\",\"Source\":\"main\",\"Binaries\":\"gitui.exe\"}}]\n"
        );
        let r = parse_search(&raw);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].id, "main/git");
        assert_eq!(r[0].name, "git");
        assert_eq!(r[1].matched.as_deref(), Some("gitui.exe"));
    }

    #[test]
    fn single_object_is_accepted() {
        let raw = format!("{MARKER}{{\"Name\":\"7zip\",\"Version\":\"24.08\"}}");
        assert_eq!(parse_list(&raw).len(), 1);
    }

    #[test]
    fn parses_status() {
        let raw = format!(
            "{MARKER}[{{\"Name\":\"git\",\"Installed Version\":\"2.45.0\",\"Latest Version\":\"2.47.1\"}}]"
        );
        let r = parse_status(&raw);
        assert_eq!(r[0].version.as_deref(), Some("2.45.0"));
        assert_eq!(r[0].available.as_deref(), Some("2.47.1"));
    }

    #[test]
    fn bootstrap_adds_run_as_admin_only_when_elevated() {
        assert!(
            bootstrap_cmd(true)
                .args
                .last()
                .unwrap()
                .contains("-RunAsAdmin")
        );
        assert!(
            !bootstrap_cmd(false)
                .args
                .last()
                .unwrap()
                .contains("-RunAsAdmin")
        );
    }

    #[test]
    fn local_search_reads_manifests() {
        let root = std::env::temp_dir().join(format!("installify-scoop-{}", std::process::id()));
        let main = root.join("buckets").join("main").join("bucket");
        let extras = root.join("buckets").join("extras").join("bucket");
        std::fs::create_dir_all(&main).unwrap();
        std::fs::create_dir_all(&extras).unwrap();
        std::fs::write(
            main.join("discordchatexporter-cli.json"),
            r#"{"version":"2.48"}"#,
        )
        .unwrap();
        std::fs::write(
            extras.join("discord.json"),
            "\u{feff}{\"version\":\"1.0.9270\",\"homepage\":\"https://discord.com\"}",
        )
        .unwrap();
        std::fs::write(extras.join("vlc.json"), "{}").unwrap();

        let r = local_search(&root, "Discord", 10);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].id, "extras/discord", "exakter Treffer zuerst");
        assert_eq!(r[0].name, "discord");
        assert_eq!(r[0].version.as_deref(), Some("1.0.9270"));
        assert_eq!(r[0].homepage.as_deref(), Some("https://discord.com"));
        assert_eq!(r[1].id, "main/discordchatexporter-cli");
        assert_eq!(buckets(&root), vec!["extras", "main"]);
        assert_eq!(local_search(&root, "discord", 1).len(), 1);
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn root_is_two_levels_above_script() {
        let p = Path::new("/home/u/scoop/shims/scoop.ps1");
        assert_eq!(root_from_script(p).unwrap(), Path::new("/home/u/scoop"));
    }

    #[test]
    fn missing_marker_gives_empty() {
        assert!(parse_search("No matches found.").is_empty());
    }
}
