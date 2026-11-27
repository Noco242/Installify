//! Kernlogik von Installify: Paketquellen (winget, Microsoft Store, Chocolatey, Scoop),
//! das Auswerten ihrer Ausgaben, die Installations-Warteschlange und das Finden
//! installierter Programme im Startmenü.
//!
//! Die Module sind so geschnitten, dass fast alles reine Funktionen sind
//! (Argumente bauen, Text auswerten). Nur [`exec`] startet echte Prozesse.

pub mod choco;
pub mod exec;
pub mod launch;
pub mod model;
pub mod progress;
pub mod providers;
pub mod queue;
pub mod remote;
pub mod scoop;
pub mod table;
pub mod text;
pub mod winget;

pub use model::*;
