//! Findet ein frisch installiertes Programm im Startmenü, damit es sich direkt
//! öffnen lässt.
//!
//! Quelle ist `Get-StartApps`: Die AppID dort lässt sich über
//! `explorer.exe shell:AppsFolder\<AppID>` starten. Weil der Explorer das
//! Programm startet, läuft es auch dann ohne Adminrechte, wenn Installify
//! selbst als Administrator läuft.

use crate::model::CommandSpec;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartApp {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "AppID")]
    pub app_id: String,
}

pub fn list_cmd() -> CommandSpec {
    CommandSpec::new(
        "powershell.exe",
        [
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Get-StartApps | Select-Object Name, AppID | ConvertTo-Json -Compress",
        ],
    )
}

pub fn parse_start_apps(raw: &str) -> Vec<StartApp> {
    let json = raw.trim();
    serde_json::from_str::<Vec<StartApp>>(json)
        .or_else(|_| serde_json::from_str::<StartApp>(json).map(|a| vec![a]))
        .unwrap_or_default()
}

pub fn launch_cmd(app_id: &str) -> CommandSpec {
    CommandSpec::new("explorer.exe", [format!(r"shell:AppsFolder\{app_id}")])
}

/// Kleinbuchstaben, nur Buchstaben/Ziffern, Klammerzusätze wie "(x64)" entfernt.
fn normalize(s: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in s.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 && c.is_alphanumeric() => out.extend(c.to_lowercase()),
            _ => {}
        }
    }
    out
}

const SKIP_WORDS: [&str; 8] = [
    "uninstall",
    "deinstall",
    "entfernen",
    "readme",
    "help",
    "hilfe",
    "website",
    "release notes",
];

fn score(app: &StartApp, name: &str, id_tail: &str) -> u32 {
    let lower = app.name.to_lowercase();
    if SKIP_WORDS.iter().any(|w| lower.contains(w)) {
        return 0;
    }
    let a = normalize(&app.name);
    if a.is_empty() {
        return 0;
    }
    let n = normalize(name);
    let t = normalize(id_tail);
    if a == n {
        100
    } else if !t.is_empty() && a == t {
        90
    } else if a.len() >= 4 && (n.starts_with(&a) || n.ends_with(&a)) {
        70
    } else if n.len() >= 3 && a.starts_with(&n) {
        60
    } else if n.len() >= 4 && a.contains(&n) {
        50
    } else if a.len() >= 5 && n.contains(&a) {
        40
    } else {
        0
    }
}

/// Bester Startmenü-Eintrag für ein Paket.
pub fn best_match<'a>(apps: &'a [StartApp], name: &str, package_id: &str) -> Option<&'a StartApp> {
    let id_tail = package_id.rsplit(['.', '/']).next().unwrap_or(package_id);
    apps.iter()
        .map(|a| (score(a, name, id_tail), a))
        .filter(|(s, _)| *s >= 40)
        .max_by(|(sa, a), (sb, b)| sa.cmp(sb).then(b.name.len().cmp(&a.name.len())))
        .map(|(_, a)| a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, id: &str) -> StartApp {
        StartApp {
            name: name.into(),
            app_id: id.into(),
        }
    }

    fn apps() -> Vec<StartApp> {
        vec![
            app("Firefox", "308046B0AF4A39CB"),
            app("Firefox Private Browsing", "308046B0AF4A39CB-private"),
            app("Visual Studio Code", "Microsoft.VisualStudioCode"),
            app("Uninstall VLC", "uninstall-vlc"),
            app("VLC media player", "{6D809377}\\VideoLAN\\VLC\\vlc.exe"),
            app("Discord", "com.squirrel.Discord.Discord"),
            app("Air", r"C:\Air.exe"),
        ]
    }

    #[test]
    fn matches_by_name_suffix() {
        let a = apps();
        assert_eq!(
            best_match(&a, "Mozilla Firefox (en-US)", "Mozilla.Firefox")
                .unwrap()
                .name,
            "Firefox"
        );
        assert_eq!(
            best_match(
                &a,
                "Microsoft Visual Studio Code",
                "Microsoft.VisualStudioCode"
            )
            .unwrap()
            .name,
            "Visual Studio Code"
        );
    }

    #[test]
    fn skips_uninstall_entries() {
        let a = apps();
        assert_eq!(
            best_match(&a, "VLC media player", "VideoLAN.VLC")
                .unwrap()
                .name,
            "VLC media player"
        );
    }

    #[test]
    fn matches_by_id_tail() {
        let a = apps();
        assert_eq!(
            best_match(&a, "discord", "Discord.Discord").unwrap().name,
            "Discord"
        );
    }

    #[test]
    fn no_false_positive_for_unrelated() {
        let a = apps();
        assert!(best_match(&a, "7-Zip", "7zip.7zip").is_none());
        // "Air" ist zu kurz, um in längeren Namen zu stecken.
        assert!(best_match(&a, "Fairphone Suite", "Fairphone.Suite").is_none());
    }

    #[test]
    fn parses_powershell_json() {
        let raw = r#"[{"Name":"Firefox","AppID":"308046B0AF4A39CB"},{"Name":"Rechner","AppID":"Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"}]"#;
        assert_eq!(parse_start_apps(raw).len(), 2);
        assert_eq!(parse_start_apps(r#"{"Name":"X","AppID":"Y"}"#).len(), 1);
        assert!(parse_start_apps("kaputt").is_empty());
    }

    #[test]
    fn launch_goes_through_explorer() {
        let c = launch_cmd("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App");
        assert_eq!(c.program, "explorer.exe");
        assert_eq!(
            c.args,
            vec![r"shell:AppsFolder\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"]
        );
    }
}
