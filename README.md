# Installify

Ein moderner App-Store für Windows. Installify durchsucht **winget**, den **Microsoft Store**, **Chocolatey** und **Scoop** gleichzeitig und installiert Apps mit einem Klick im Hintergrund, ohne Konsolenfenster.

## Funktionen

- **Eine Suche über alle Quellen**: Gibt es dieselbe App in mehreren Quellen, erscheint sie als eine Karte. Auf der Karte oder in der Detailansicht wählst du, worüber installiert wird.
- **Startseite** mit kuratierten Kategorien (Browser, Gaming, Entwicklung …)
- **Stille Installation** im Hintergrund, mit Fortschrittsanzeige und Warteschlange
- **Mehrfachauswahl**: mehrere Apps anhaken und nacheinander installieren
- **Öffnen nach der Installation** (optional automatisch) und Windows-Benachrichtigung, sobald eine Installation fertig ist
- **Updates**: alle verfügbaren Updates anzeigen, einzeln oder alle auf einmal installieren
- **Installiert**: alle Programme auflisten, öffnen oder deinstallieren
- **Adminrechte**: Installify fragt beim Start einmal, ob es als Administrator neu starten soll. Danach laufen alle Installationen ohne einzelne UAC-Abfragen. Programme, die du über Installify öffnest, starten trotzdem mit normalen Rechten (über den Explorer).
- Deutsch und Englisch, helles und dunkles Design
- Chocolatey und Scoop lassen sich in den Einstellungen mit einem Klick einrichten

## Aufbau

| Ordner | Inhalt |
| --- | --- |
| `crates/installify-core` | Rust-Kern ohne Tauri: Parser für winget/Chocolatey/Scoop, Warteschlange, Fortschritt, Startmenü-Suche. Läuft auch unter Linux und wird in der CI getestet. |
| `src-tauri` | Tauri-App: Befehle für die Oberfläche, Hintergrund-Worker, Adminrechte, Benachrichtigungen |
| `src` | React-Oberfläche (TypeScript). Ohne Tauri, also im Browser und in Tests, springt ein Mock-Backend ein (`src/lib/mock.ts`). |
| `.gitea/workflows/ci.yml` | CI: Tests, Windows-Build (x64 + ARM64), Release bei Tags |

Die winget-Ausgabe wird spaltenweise gelesen und hängt nicht an der Systemsprache. Die Testdaten in `crates/installify-core/tests/fixtures` sind echte Ausgaben eines deutschen Windows.

## Entwickeln

Voraussetzungen: Node.js 22+, Rust (stable), Windows mit winget.

```powershell
npm install
```

```powershell
npm run tauri dev
```

Nur die Oberfläche im Browser, mit Mock-Daten:

```powershell
npm run dev
```

### Tests

```powershell
cargo test -p installify-core
```

```powershell
npm test
```

Tests gegen das echte winget (suchen und lesen nur, installieren nichts):

```powershell
cargo test -p installify-core --test live_winget -- --ignored
```

Prüfen, ob alle Paket-IDs der Startseite in winget existieren:

```powershell
powershell -File scripts/verify-catalog.ps1
```

## Build und Release

Die CI läuft auf dem Gitea-Runner (Linux) und baut die Windows-Exe per Cross-Compile mit `cargo-xwin` und NSIS:

- jeder Push: Rust- und Frontend-Tests
- Push auf `main`: zusätzlich Installer und portable Exe für x64 und ARM64 als Artefakte
- Tag `v*` (z. B. `v0.2.0`): zusätzlich ein Gitea-Release mit allen Dateien

```powershell
git tag v0.1.0
```

```powershell
git push gitea v0.1.0
```

Lokal unter Windows bauen:

```powershell
npm run tauri build
```

## Hinweis zu "install" im Dateinamen

Windows hält Programme mit "install" im Namen für Installer und verlangt Adminrechte. Deshalb hat `installify.exe` ein Manifest mit `asInvoker` (`src-tauri/app.manifest`). Aus demselben Grund heißen die Rust-Bibliotheken `appcore` und `app_lib`.

## Später: Linux und macOS

Tauri baut auch für Linux und macOS. Dafür kämen weitere Quellen dazu (z. B. Flatpak/apt bzw. Homebrew), die als weitere Variante von `Source` in `installify-core` umgesetzt werden.
