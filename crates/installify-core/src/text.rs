//! Aufbereitung roher Konsolenausgabe.

use regex::Regex;
use std::sync::LazyLock;

static ANSI: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\x1b\[[0-9;?]*[ -/]*[@-~]|\x1b\][^\x07]*\x07").unwrap());

/// Entfernt ANSI-Farbcodes und Steuerzeichen.
pub fn strip_ansi(s: &str) -> String {
    ANSI.replace_all(s, "").into_owned()
}

/// Zerlegt Konsolenausgabe in die Zeilen, die ein Mensch am Ende sehen würde.
///
/// winget überschreibt Fortschrittsanzeigen mit `\r`. Pro Zeile zählt deshalb
/// nur der Text nach dem letzten `\r`, der nicht leer ist.
pub fn visible_lines(raw: &str) -> Vec<String> {
    let clean = strip_ansi(raw);
    clean
        .split('\n')
        .map(|line| {
            let line = line.strip_suffix('\r').unwrap_or(line);
            line.rsplit('\r')
                .find(|seg| !seg.trim().is_empty())
                .unwrap_or("")
                .to_string()
        })
        .collect()
}

/// Prüft, ob eine Zeile nur aus Spinner-/Fortschrittszeichen besteht.
pub fn is_noise(line: &str) -> bool {
    let t = line.trim();
    t.is_empty()
        || t.chars()
            .all(|c| matches!(c, '-' | '\\' | '|' | '/' | '█' | '▒' | '░' | '▓' | ' '))
}

/// Leere Strings werden zu `None`.
pub fn non_empty(s: impl AsRef<str>) -> Option<String> {
    let t = s.as_ref().trim();
    if t.is_empty() {
        None
    } else {
        Some(t.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_lines_drops_overwritten_spinner() {
        let raw = "   - \r   \\ \rName  ID\r\n----\r\nFoo   Bar\n";
        assert_eq!(
            visible_lines(raw),
            vec!["Name  ID", "----", "Foo   Bar", ""]
        );
    }

    #[test]
    fn strips_ansi_codes() {
        assert_eq!(strip_ansi("\x1b[32mgrün\x1b[0m"), "grün");
    }

    #[test]
    fn detects_noise() {
        assert!(is_noise("  ██████▒▒▒▒  "));
        assert!(is_noise(" \\ "));
        assert!(!is_noise("Installiert"));
    }
}
