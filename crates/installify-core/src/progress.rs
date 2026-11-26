//! Erkennt Fortschritt in Ausgabezeilen von winget, Chocolatey und Scoop.

use regex::Regex;
use std::sync::LazyLock;

static SIZE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)([\d.,]+)\s*(B|KB|MB|GB|KiB|MiB|GiB)\s*/\s*([\d.,]+)\s*(B|KB|MB|GB|KiB|MiB|GiB)",
    )
    .unwrap()
});
static PERCENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\d{1,3}(?:[.,]\d+)?)\s?%").unwrap());

fn number(s: &str) -> Option<f64> {
    s.replace(',', ".").parse().ok()
}

fn unit_factor(u: &str) -> f64 {
    match u
        .to_ascii_uppercase()
        .trim_end_matches("IB")
        .trim_end_matches('B')
    {
        "K" => 1024.0,
        "M" => 1024.0 * 1024.0,
        "G" => 1024.0 * 1024.0 * 1024.0,
        _ => 1.0,
    }
}

/// Fortschritt als Wert zwischen 0.0 und 1.0, falls die Zeile einen enthält.
pub fn parse_progress(line: &str) -> Option<f32> {
    if let Some(c) = SIZE.captures(line) {
        let done = number(&c[1])? * unit_factor(&c[2]);
        let total = number(&c[3])? * unit_factor(&c[4]);
        if total > 0.0 {
            return Some((done / total).clamp(0.0, 1.0) as f32);
        }
    }
    if let Some(c) = PERCENT.captures(line) {
        let p = number(&c[1])?;
        if (0.0..=100.0).contains(&p) {
            return Some((p / 100.0) as f32);
        }
    }
    None
}

/// Zeile ohne Balkenzeichen, als Statusmeldung brauchbar.
pub fn status_text(line: &str) -> Option<String> {
    let cleaned: String = line
        .chars()
        .filter(|c| !matches!(c, '█' | '▒' | '░' | '▓'))
        .collect();
    let t = cleaned.trim();
    if crate::text::is_noise(t) || parse_progress(t).is_some() && t.len() < 40 {
        None
    } else {
        Some(t.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_winget_download_bar() {
        let p = parse_progress("  ██████████▒▒▒▒▒▒▒▒▒▒  25.0 MB / 50.0 MB").unwrap();
        assert!((p - 0.5).abs() < 0.001);
    }

    #[test]
    fn parses_mixed_units() {
        let p = parse_progress("512 KB / 1.00 MB").unwrap();
        assert!((p - 0.5).abs() < 0.001);
    }

    #[test]
    fn parses_percent() {
        assert_eq!(parse_progress("  ████  42%"), Some(0.42));
        assert_eq!(
            parse_progress("Progress: Downloading firefox 160.0.1... 7%"),
            Some(0.07)
        );
    }

    #[test]
    fn ignores_lines_without_progress() {
        assert_eq!(parse_progress("Installer-Hash erfolgreich überprüft"), None);
        assert_eq!(parse_progress("Version 160.0.1"), None);
    }

    #[test]
    fn status_text_skips_bars() {
        assert_eq!(status_text("  ██████▒▒▒  10%"), None);
        assert_eq!(
            status_text("Paketinstallation wird gestartet..."),
            Some("Paketinstallation wird gestartet...".into())
        );
    }
}
