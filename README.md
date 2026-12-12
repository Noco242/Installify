# Installify

Ein moderner App-Store für Windows. Installify durchsucht **winget**, den **Microsoft Store**, **Chocolatey** und **Scoop** gleichzeitig und installiert Apps mit einem Klick im Hintergrund, ohne Konsolenfenster.

## Installieren

1. Auf der [Release-Seite](https://github.com/Noco242/Installify/releases/latest) den Installer herunterladen:
   - `Installify_…_x64-setup.exe` für die meisten PCs
   - `Installify_…_arm64-setup.exe` für Windows auf ARM (z. B. Snapdragon)
2. Datei starten und dem Assistenten folgen.

Voraussetzung ist Windows 10 oder 11 mit **winget** („App-Installer“ aus dem Microsoft Store, meist schon vorhanden).

Installify ist nicht digital signiert. Windows SmartScreen kann deshalb beim ersten Start warnen. Lade die Datei nur von der Release-Seite oben. Mit „Weitere Informationen“ → „Trotzdem ausführen“ geht es weiter.

Ohne Installation läuft die Datei `Installify_…_portable.exe`.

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
- Chocolatey und Scoop lassen sich in den Einstellungen mit einem Klick einrichten (bei Scoop inklusive Bucket „extras“)
- **Filter in der Suche** (Quelle, nur passende Namen, Installierte ausblenden) und Hinweise „Empfohlen“/„Beliebt“, damit man die richtige App findet
- Schlägt eine Installation fehl, bietet Installify eine andere Quelle derselben App an
- **Hintergrundmodus**: startet mit Windows als Symbol in der Taskleiste, sucht alle 6 Stunden nach Updates, meldet neue per Benachrichtigung und installiert sie auf Wunsch direkt über das Symbol. Ein zweiter Start öffnet das vorhandene Fenster.

## Aufbau

| Ordner | Inhalt |
| --- | --- |
| `crates/installify-core` | Rust-Kern ohne Tauri: Parser für winget/Chocolatey/Scoop, Warteschlange, Fortschritt, Startmenü-Suche. Läuft auch unter Linux und wird in der CI getestet. |
| `src-tauri` | Tauri-App: Befehle für die Oberfläche, Hintergrund-Worker, Adminrechte, Benachrichtigungen |
| `src` | React-Oberfläche (TypeScript). Ohne Tauri, also im Browser und in Tests, springt ein Mock-Backend ein (`src/lib/mock.ts`). |
| `integrations/logi-options` | Plugin für Logi Options+: Installify-Aktionen im Actions Ring, Haptik auf der MX Master 4 |
| `.github/workflows/ci.yml` | GitHub: Tests bei jedem Push und bei Pull Requests |
| `.github/workflows/release.yml` | GitHub: baut bei Tags die Installer (x64 + ARM64) und legt das Release an |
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

### Neue Version veröffentlichen

1. Version in `package.json`, `src-tauri/tauri.conf.json` und `src-tauri/Cargo.toml` erhöhen.
2. Neuerungen oben in `src/lib/changelog.ts` eintragen (Deutsch und Englisch). Nach dem Update zeigt Installify sie beim ersten Start in einem Fenster an.
3. Tag `vX.Y.Z` pushen. Der neue Installer aktualisiert eine vorhandene Installation einfach.

## Fernsteuerung

Andere Programme können Installify über die Named Pipe `\\.\pipe\installify-<benutzer>` steuern (JSON-Zeilen, nur für den eigenen Benutzer). Methoden sind `ping`, `show`, `status`, `checkUpdates`, `installUpdates` und `subscribe` (Ereignisse wie „Auftrag fertig“). Pipe und Exe-Pfad stehen in `%LOCALAPPDATA%\de.noahbeck.installify\remote.json`. Dieselben Aktionen gehen auch per Schalter: `installify.exe --show`, `--check-updates` oder `--install-updates`. Das Protokoll steht in `crates/installify-core/src/remote.rs`. Genutzt wird es vom [Logi-Options+-Plugin](integrations/logi-options/README.md).

## Hinweis zu "install" im Dateinamen

Windows hält Programme mit "install" im Namen für Installer und verlangt Adminrechte. Deshalb hat `installify.exe` ein Manifest mit `asInvoker` (`src-tauri/app.manifest`). Aus demselben Grund heißen die Rust-Bibliotheken `appcore` und `app_lib`.

## Später: Linux und macOS

Tauri baut auch für Linux und macOS. Dafür kämen weitere Quellen dazu (z. B. Flatpak/apt bzw. Homebrew), die als weitere Variante von `Source` in `installify-core` umgesetzt werden.
