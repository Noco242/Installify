//! winget (Quellen `winget` und `msstore`): Argumente bauen und Ausgaben lesen.

use crate::model::*;
use crate::table::parse_table;
use crate::text::{non_empty, visible_lines};

pub const PROGRAM: &str = "winget";

const COMMON: [&str; 2] = ["--disable-interactivity", "--accept-source-agreements"];

fn with_common(mut args: Vec<String>) -> CommandSpec {
    args.extend(COMMON.iter().map(|s| s.to_string()));
    CommandSpec::new(PROGRAM, args)
}

fn s(v: &str) -> String {
    v.to_string()
}

pub fn search_cmd(query: &str, source: Source, count: u32) -> CommandSpec {
    with_common(vec![
        s("search"),
        s(query),
        s("--source"),
        s(source.as_str()),
        s("--count"),
        count.to_string(),
    ])
}

pub fn show_cmd(id: &str, source: Source) -> CommandSpec {
    with_common(vec![
        s("show"),
        s("--id"),
        s(id),
        s("--exact"),
        s("--source"),
        s(source.as_str()),
    ])
}

pub fn list_cmd() -> CommandSpec {
    with_common(vec![s("list")])
}

pub fn upgrades_cmd() -> CommandSpec {
    with_common(vec![s("upgrade"), s("--include-unknown")])
}

pub fn action_cmd(action: Action, id: &str, source: Option<Source>) -> CommandSpec {
    let mut args = match action {
        Action::Install => vec![s("install")],
        Action::Upgrade => vec![s("upgrade"), s("--include-unknown")],
        Action::Uninstall => vec![s("uninstall")],
    };
    args.extend([s("--id"), s(id), s("--exact"), s("--silent")]);
    if let Some(src) = source {
        args.extend([s("--source"), s(src.as_str())]);
    }
    if action != Action::Uninstall {
        args.push(s("--accept-package-agreements"));
    }
    with_common(args)
}

/// winget kürzt zu lange Werte mit `…`. Solche IDs sind nicht installierbar.
fn usable_id(id: &str) -> bool {
    !id.is_empty() && !id.ends_with('…')
}

pub fn parse_search(raw: &str, source: Source) -> Vec<Package> {
    let Some(table) = parse_table(raw) else {
        return Vec::new();
    };
    // Spalten: Name, ID, Version, [Übereinstimmung], [Quelle]
    let has_match = table.headers.len() >= 5
        || (table.headers.len() == 4
            && !table
                .rows
                .iter()
                .all(|r| r[3].is_empty() || Source::from_winget_column(&r[3]).is_some()));
    table
        .rows
        .into_iter()
        .filter(|r| r.len() >= 2 && usable_id(&r[1]))
        .map(|r| Package {
            id: r[1].clone(),
            name: r[0].clone(),
            version: r.get(2).and_then(non_empty).filter(|v| v != "Unknown"),
            source,
            matched: if has_match {
                r.get(3).and_then(non_empty)
            } else {
                None
            },
            homepage: None,
            icon: None,
            downloads: None,
        })
        .collect()
}

/// Liest `winget list` und `winget upgrade`.
///
/// Spalten: Name, ID, Version, [Verfügbar], [Quelle]. Ob die vierte Spalte
/// "Verfügbar" oder "Quelle" ist, wird an den Werten erkannt.
pub fn parse_installed(raw: &str) -> Vec<InstalledPackage> {
    let Some(table) = parse_table(raw) else {
        return Vec::new();
    };
    let n = table.headers.len();
    let last_is_source = n >= 4
        && table
            .rows
            .iter()
            .all(|r| r[n - 1].is_empty() || Source::from_winget_column(&r[n - 1]).is_some());
    let available_col = match (n, last_is_source) {
        (5.., true) => Some(3),
        (4.., false) => Some(3),
        _ => None,
    };
    table
        .rows
        .into_iter()
        .filter(|r| r.len() >= 3 && usable_id(&r[1]))
        .map(|r| InstalledPackage {
            id: r[1].clone(),
            name: r[0].clone(),
            version: non_empty(&r[2]),
            available: available_col.and_then(|i| non_empty(&r[i])),
            source: if last_is_source {
                Source::from_winget_column(&r[n - 1])
            } else {
                None
            },
        })
        .collect()
}

/// Ordnet lokalisierte Schlüssel aus `winget show` einem Feld zu.
fn field_for(key: &str) -> Option<&'static str> {
    Some(match key.to_lowercase().as_str() {
        "version" => "version",
        "publisher" | "herausgeber" => "publisher",
        "publisher url" | "herausgeber-url" => "publisher_url",
        "author" | "autor" => "author",
        "description" | "beschreibung" => "description",
        "homepage" | "startseite" => "homepage",
        "license" | "lizenz" => "license",
        "license url" | "lizenz-url" => "license_url",
        "release notes url" | "versionshinweise-url" | "url der versionshinweise" => {
            "release_notes_url"
        }
        "tags" | "markierungen" => "tags",
        _ => return None,
    })
}

/// Schreibt einen gesammelten Wert aus `winget show` in die Details.
fn flush(
    field: Option<&'static str>,
    inline: Option<String>,
    multi: &mut Vec<String>,
    d: &mut PackageDetails,
) {
    let Some(field) = field else {
        multi.clear();
        return;
    };
    if field == "tags" {
        d.tags.extend(multi.drain(..).filter(|t| !t.is_empty()));
        if let Some(v) = inline {
            d.tags.extend(v.split_whitespace().map(String::from));
        }
        return;
    }
    let value = match inline {
        Some(v) if multi.is_empty() => Some(v),
        Some(v) => Some(format!("{v}\n{}", multi.join("\n"))),
        None => non_empty(multi.join("\n")),
    };
    multi.clear();
    let slot = match field {
        "version" => &mut d.version,
        "publisher" => &mut d.publisher,
        "publisher_url" => &mut d.publisher_url,
        "author" => &mut d.author,
        "description" => &mut d.description,
        "homepage" => &mut d.homepage,
        "license" => &mut d.license,
        "license_url" => &mut d.license_url,
        "release_notes_url" => &mut d.release_notes_url,
        _ => return,
    };
    *slot = value.map(|v| v.trim().to_string());
}

/// Liest `winget show`.
pub fn parse_show(raw: &str, fallback_id: &str) -> Option<PackageDetails> {
    let lines = visible_lines(raw);
    let mut details = PackageDetails {
        id: fallback_id.to_string(),
        ..Default::default()
    };

    // Erste Zeile: "Gefunden VLC media player [VideoLAN.VLC]" / "Found ... [...]"
    let mut found = false;
    let mut iter = lines.iter().map(|l| l.trim_end());
    for line in iter.by_ref() {
        let t = line.trim();
        if let (Some(open), true) = (t.rfind(" ["), t.ends_with(']')) {
            let head = &t[..open];
            details.id = t[open + 2..t.len() - 1].to_string();
            details.name = head
                .split_once(' ')
                .map(|(_, n)| n)
                .unwrap_or(head)
                .to_string();
            found = true;
            break;
        }
    }
    if !found {
        return None;
    }

    let mut current: Option<&'static str> = None;
    let mut multi: Vec<String> = Vec::new();

    let mut inline: Option<String> = None;
    for line in iter {
        if line.starts_with(' ') || line.trim().is_empty() {
            if current.is_some() {
                // Einrückung um zwei Zeichen entfernen, tiefere Einrückung behalten.
                multi.push(
                    line.strip_prefix("  ")
                        .unwrap_or(line)
                        .trim_end()
                        .to_string(),
                );
            }
            continue;
        }
        flush(current, inline.take(), &mut multi, &mut details);
        let (key, value) = match line.split_once(':') {
            Some((k, v)) => (k.trim(), v.trim()),
            None => (line.trim(), ""),
        };
        current = field_for(key);
        inline = non_empty(value);
    }
    flush(current, inline, &mut multi, &mut details);
    Some(details)
}

/// Bekannte winget-Fehlercodes in verständlicher Form.
pub fn describe_exit_code(code: i32) -> Option<&'static str> {
    match code as u32 {
        0x8A15_002B => Some("no_applicable_update"),
        0x8A15_0014 => Some("not_found"),
        0x8A15_0061 => Some("already_installed"),
        0x8A15_0109 => Some("reboot_required"),
        0x8A15_0101 => Some("in_use"),
        0x8A15_0111 => Some("in_use"),
        0x8A15_010C => Some("cancelled"),
        0x8A15_0007 => Some("cancelled"),
        0x8A15_0006 => Some("installer_failed"),
        0x8A15_0102 => Some("install_in_progress"),
        0x8A15_0105 => Some("disk_full"),
        0x8A15_0107 => Some("no_network"),
        0x8A15_010F => Some("blocked_by_policy"),
        0x8A15_0113 => Some("system_not_supported"),
        _ => None,
    }
}

/// Fehlerart aus dem Ausgabetext, wenn der Exit-Code nichts Bekanntes ist.
pub fn classify_failure(raw: &str) -> Option<&'static str> {
    let lower = raw.to_lowercase();
    if lower.contains("technolog") {
        // "...die Installationstechnologie unterscheidet sich..." /
        // "...installer technology is different..."
        return Some("technology_mismatch");
    }
    if log_path(raw).is_some()
        || lower.contains("installer failed")
        || lower.contains("installationsprogramm ist mit")
        || lower.contains("fehlercode des installationsprogramms")
    {
        return Some("installer_failed");
    }
    None
}

/// Pfad zum Installationsprotokoll, das winget bei Fehlern nennt.
pub fn log_path(raw: &str) -> Option<String> {
    visible_lines(raw).into_iter().rev().find_map(|l| {
        if !l.contains("DiagOutputDir") {
            return None;
        }
        let start = l.find(":\\")?.checked_sub(1)?;
        Some(l[start..].trim().to_string())
    })
}

/// Exit-Codes, nach denen trotzdem alles in Ordnung ist.
pub fn is_success(code: i32) -> bool {
    matches!(
        describe_exit_code(code),
        Some("no_applicable_update" | "already_installed" | "reboot_required")
    ) || code == 0
}

/// Letzte aussagekräftige Zeile einer Ausgabe, z. B. als Fehlermeldung.
pub fn summarize_error(raw: &str) -> Option<String> {
    visible_lines(raw)
        .into_iter()
        .map(|l| l.trim().to_string())
        .rfind(|l| !crate::text::is_noise(l) && !l.contains("DiagOutputDir"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_installer_failures() {
        let log = r"C:\Users\x\AppData\Local\Packages\Microsoft.DesktopAppInstaller_8wekyb3d8bbwe\LocalState\DiagOutputDir\ArtCraft.WordCraft.log";
        let raw = format!(
            "Installer failed with exit code: 1603\nDas Installationsprotokoll ist verfügbar unter: {log}\n"
        );
        let raw = raw.as_str();
        assert_eq!(classify_failure(raw), Some("installer_failed"));
        assert_eq!(log_path(raw).as_deref(), Some(log));
        assert_eq!(
            summarize_error(raw).as_deref(),
            Some("Installer failed with exit code: 1603")
        );
    }

    #[test]
    fn detects_technology_mismatch() {
        let raw = "Es wurde eine neuere Version gefunden, die Installationstechnologie unterscheidet sich jedoch von der aktuellen installierten Version.";
        assert_eq!(classify_failure(raw), Some("technology_mismatch"));
        assert_eq!(classify_failure("Alles gut"), None);
    }

    #[test]
    fn install_args_are_silent_and_exact() {
        let c = action_cmd(Action::Install, "Mozilla.Firefox", Some(Source::Winget));
        assert_eq!(c.program, "winget");
        for flag in [
            "install",
            "--exact",
            "--silent",
            "--accept-package-agreements",
            "--accept-source-agreements",
            "--disable-interactivity",
        ] {
            assert!(c.args.iter().any(|a| a == flag), "fehlt: {flag}");
        }
        let id_pos = c.args.iter().position(|a| a == "--id").unwrap();
        assert_eq!(c.args[id_pos + 1], "Mozilla.Firefox");
    }

    #[test]
    fn uninstall_has_no_package_agreement_flag() {
        let c = action_cmd(Action::Uninstall, "X", None);
        assert!(!c.args.iter().any(|a| a == "--accept-package-agreements"));
        assert!(!c.args.iter().any(|a| a == "--source"));
    }

    #[test]
    fn known_exit_codes() {
        assert!(is_success(0));
        assert!(is_success(0x8A15_002Bu32 as i32));
        assert!(!is_success(1));
        assert_eq!(describe_exit_code(0x8A15_0014u32 as i32), Some("not_found"));
    }
}
