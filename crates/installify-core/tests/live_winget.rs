//! Tests gegen das echte winget dieses Rechners. Sie installieren nichts,
//! sondern suchen und lesen nur. Standardmäßig ausgeschaltet, weil CI kein winget hat:
//!
//!     cargo test -p installify-core --test live_winget -- --ignored

#![cfg(windows)]

use appcore::providers::Providers;
use appcore::{Source, exec, launch, winget};
use std::time::Duration;

#[tokio::test]
#[ignore]
async fn detects_winget() {
    let p = Providers::detect().await;
    assert!(p.winget, "winget sollte gefunden werden");
}

#[tokio::test]
#[ignore]
async fn searches_winget_and_store_in_parallel() {
    let p = Providers::detect().await;
    let r = p
        .search("spotify", &[Source::Winget, Source::Msstore])
        .await;
    assert!(r.errors.is_empty(), "{:?}", r.errors);
    assert!(r.packages.iter().any(|p| p.id == "Spotify.Spotify"));
    assert!(
        r.packages
            .iter()
            .any(|p| p.id == "9NCBCSZSJRSB" && p.source == Source::Msstore)
    );
}

#[tokio::test]
#[ignore]
async fn loads_details() {
    let p = Providers::detect().await;
    let d = p.details("Git.Git", Source::Winget).await.unwrap().unwrap();
    assert_eq!(d.id, "Git.Git");
    assert!(d.homepage.is_some());
    assert!(d.description.is_some());
}

#[tokio::test]
#[ignore]
async fn lists_installed_and_upgrades() {
    let p = Providers::detect().await;
    let installed = p.installed(false).await;
    assert!(installed.len() > 10);
    assert!(installed.iter().any(|p| p.id == "Microsoft.AppInstaller"));
    let upgrades = p.installed(true).await;
    assert!(upgrades.iter().all(|p| p.available.is_some()));
}

#[tokio::test]
#[ignore]
async fn streams_output_without_console() {
    let (_tx, rx) = tokio::sync::oneshot::channel();
    let mut lines = 0;
    let r = exec::run_streaming(
        &winget::show_cmd("VideoLAN.VLC", Source::Winget),
        |_| lines += 1,
        rx,
    )
    .await
    .unwrap();
    assert_eq!(r.code, Some(0));
    assert!(lines > 5);
}

#[tokio::test]
#[ignore]
async fn finds_start_menu_entries() {
    let out = exec::run(&launch::list_cmd(), Duration::from_secs(30))
        .await
        .unwrap();
    let apps = launch::parse_start_apps(&out.stdout);
    assert!(apps.len() > 5, "Startmenü sollte Einträge haben");
}
