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

/// Installiert Scoop selbst mit dem offiziellen Installationsskript.
/// Als Administrator verweigert das Skript ohne `-RunAsAdmin` den Dienst.
pub fn bootstrap_cmd(elevated: bool) -> CommandSpec {
    let admin = if elevated { " -RunAsAdmin" } else { "" };
    powershell(format!(
        "$f = Join-Path $env:TEMP 'installify-scoop-setup.ps1'; Invoke-RestMethod -Uri 'https://get.scoop.sh' -OutFile $f; & $f{admin}; Remove-Item $f -ErrorAction SilentlyContinue"
    ))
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
    fn missing_marker_gives_empty() {
        assert!(parse_search("No matches found.").is_empty());
    }
}
