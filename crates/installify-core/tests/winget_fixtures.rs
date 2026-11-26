//! Tests gegen echte winget-Ausgaben (deutsches Windows), aufgenommen am 2026-11-26.

use appcore::{Source, winget};

fn fixture(name: &str) -> String {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    // PowerShell schreibt mit `>` UTF-16 LE mit BOM.
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let u16s: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(&bytes)
            .trim_start_matches('\u{feff}')
            .to_string()
    }
}

#[test]
fn search_firefox() {
    let r = winget::parse_search(&fixture("winget_search_de.txt"), Source::Winget);
    assert!(r.len() > 10);
    let ff = &r[0];
    assert_eq!(ff.id, "Mozilla.Firefox");
    assert_eq!(ff.name, "Mozilla Firefox (en-US)");
    assert_eq!(ff.version.as_deref(), Some("160.0.1"));
    assert_eq!(ff.matched.as_deref(), Some("Moniker: firefox"));
    assert!(
        r.iter()
            .all(|p| p.source == Source::Winget && !p.id.is_empty())
    );
}

#[test]
fn search_msstore_without_match_column() {
    let r = winget::parse_search(&fixture("winget_search_msstore_de.txt"), Source::Msstore);
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].id, "9NCBCSZSJRSB");
    assert_eq!(r[0].name, "Spotify - Music and Podcasts");
    assert_eq!(r[0].version, None, "\"Unknown\" wird zu None");
    assert_eq!(r[0].matched, None);
}

#[test]
fn upgrade_list() {
    let r = winget::parse_installed(&fixture("winget_upgrade_de.txt"));
    assert_eq!(
        r.len(),
        31,
        "Fußzeile '31 Aktualisierungen verfügbar.' zählt nicht mit"
    );
    let air = r.iter().find(|p| p.id == "JetBrains.Air.Preview").unwrap();
    assert_eq!(air.version.as_deref(), Some("262.1037 Public Preview"));
    assert_eq!(air.available.as_deref(), Some("262.1102.13"));
    assert_eq!(air.source, Some(Source::Winget));
    let wsl = r.iter().find(|p| p.id == "Microsoft.WSL").unwrap();
    assert_eq!(wsl.name, "Windows-Subsystem für Linux");
}

#[test]
fn installed_list_with_unknown_sources() {
    let r = winget::parse_installed(&fixture("winget_list_de.txt"));
    assert!(r.len() > 100);
    let msix = r
        .iter()
        .find(|p| p.id.starts_with("MSIX\\AirShellExt"))
        .unwrap();
    assert_eq!(msix.source, None);
    assert_eq!(msix.available, None);
    let installer = r.iter().find(|p| p.id == "Microsoft.AppInstaller").unwrap();
    assert_eq!(installer.source, Some(Source::Winget));
    assert_eq!(installer.available, None);
}

#[test]
fn show_vlc_german() {
    let raw = fixture("winget_show_vlc_de.txt");
    let d = winget::parse_show(&raw, "VideoLAN.VLC").unwrap();
    assert_eq!(d.id, "VideoLAN.VLC");
    assert_eq!(d.name, "VLC media player");
    assert_eq!(d.version.as_deref(), Some("3.0.24"));
    assert_eq!(d.publisher.as_deref(), Some("VideoLAN"));
    assert_eq!(d.homepage.as_deref(), Some("https://www.videolan.org/vlc/"));
    assert_eq!(d.license.as_deref(), Some("GPL-2.0"));
    assert!(
        d.description
            .as_deref()
            .unwrap()
            .starts_with("VLC is a free and open source")
    );
    assert!(
        d.description
            .as_deref()
            .unwrap()
            .contains("Simple, fast and powerful")
    );
    assert!(d.tags.contains(&"media-player".to_string()));
    assert_eq!(
        d.tags.len(),
        8,
        "Installer-Abschnitt landet nicht in den Tags"
    );
}

#[test]
fn show_english() {
    let raw = "Found Git [Git.Git]\nVersion: 2.47.1\nPublisher: The Git Development Community\nDescription: Git is a free and open source distributed version control system.\nHomepage: https://git-scm.com/\nLicense: GPL-2.0\nTags:\n  git\n  vcs\nInstaller:\n  Installer Type: inno\n";
    let d = winget::parse_show(raw, "Git.Git").unwrap();
    assert_eq!(d.name, "Git");
    assert_eq!(
        d.publisher.as_deref(),
        Some("The Git Development Community")
    );
    assert_eq!(d.tags, vec!["git", "vcs"]);
}

#[test]
fn show_not_found() {
    assert!(
        winget::parse_show(
            "Es wurde kein Paket gefunden, das den Eingabekriterien entspricht.",
            "X"
        )
        .is_none()
    );
}
