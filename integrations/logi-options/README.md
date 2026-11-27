# Installify für Logi Options+ (Actions Ring und MX Master 4)

Plugin für den Logi Plugin Service, der zu Logi Options+ gehört. Es bringt drei
Installify-Aktionen in Logi Options+. Die Aktionen lassen sich auf den **Actions Ring**,
auf Maustasten oder auf die MX Creative Console legen:

| Aktion | Was passiert |
| --- | --- |
| Installify öffnen | zeigt das Fenster (startet Installify, falls es nicht läuft) |
| Nach Updates suchen | Installify sucht im Hintergrund; die Maus meldet das Ergebnis |
| Alle Updates installieren | stellt alle Updates in die Warteschlange; der Titel zeigt die Anzahl |

Mit einer **MX Master 4** gibt es dazu Haptik-Feedback:

| Ereignis | Wellenform (Standard) |
| --- | --- |
| Befehl angenommen | `sharp_state_change` |
| Installation/Update fertig | `completed` |
| Installation/Update fehlgeschlagen | `angry_alert` |
| Mehrere Aufträge ohne Fehler erledigt | `firework` |
| Updates gefunden | `happy_alert` |
| Keine Updates (nach „Nach Updates suchen“) | `subtle_collision` |
| Installify nicht erreichbar | `mad` |

Die Zuordnung steht in [`src/package/events/extra/eventMapping.yaml`](src/package/events/extra/eventMapping.yaml).
Hintergrundprüfungen melden sich nur, wenn es mehr Updates geworden sind.

## Voraussetzungen

- **Logi Options+** in einer aktuellen Version mit Logi Plugin Service ab 6.4 (Haptik gibt
  es ab Plugin API 6.2.1 / Options+ 1.95; das Gerüst baut mit .NET 10, das braucht 6.4).
  Logi Options+ liefert `PluginApi.dll` unter `C:\Program Files\Logi\LogiPluginService\`.
- **.NET 10 SDK** zum Bauen: <https://dotnet.microsoft.com/download/dotnet/10.0>.
  Auf Windows on ARM das ARM64-SDK nehmen. Die Plugin-DLL ist plattformneutral (AnyCPU)
  und läuft auch im Plugin Service, der als x64 unter Emulation läuft.
- **Installify ab der Version mit Fernsteuerung** (nach 0.2.0). Erst diese Version öffnet
  die Pipe und schreibt `remote.json`.

Für die lokale Entwicklung braucht es **kein Logitech-Developer-Konto**. Ein Konto ist
erst nötig, um das Plugin im Logi Marketplace zu veröffentlichen
(<https://marketplace.logi.com/contribute>).

## Bauen und in Logi Options+ laden

```powershell
cd integrations\logi-options\src
dotnet build -c Debug
```

Der Debug-Build macht drei Dinge:

1. Er legt das Plugin in `integrations\logi-options\bin\Debug\` ab (Paketdateien und `bin\InstallifyPlugin.dll`).
2. Er schreibt `%LOCALAPPDATA%\Logi\LogiPluginService\Plugins\InstallifyPlugin.link`, damit der
   Plugin Service das Plugin direkt aus dem Build-Ordner lädt.
3. Er lädt das Plugin über `loupedeck:plugin/Installify/reload` neu.

Taucht das Plugin nicht auf, in Logi Options+ unter *Einstellungen* „Logi Plugin Service neu
starten“ wählen.

**Aktionen zuweisen:** In Logi Options+ die MX Master 4 auswählen und dann *Actions Ring*.
Unter *Alle Aktionen → Installierte Plugins → Installify* stehen die drei Aktionen. Von dort
auf einen Platz im Ring ziehen. Für eine Maustaste geht es genauso.

**Entfernen:** `dotnet clean` löscht Build-Ordner und `.link`-Datei.

## Herunterladen und installieren

Die fertige Datei `Installify_<version>.lplug4` hängt am jeweiligen Installify-Release auf
Gitea. Ein **Doppelklick** installiert sie: Logi Options+ öffnet `.lplug4`-Dateien mit
`LogiPluginServiceTool.exe install-plugin`. Danach stehen die Aktionen unter
*Alle Aktionen → Installierte Plugins → Installify*.

Das Plugin braucht eine Installify-Version mit Fernsteuerung (nach 0.2.0).

## Paketieren (`.lplug4`)

```powershell
dotnet tool install --global LogiPluginTool   # einmalig
powershell -ExecutionPolicy Bypass -File scripts\pack-logi-plugin.ps1              # baut, packt, prüft
powershell -ExecutionPolicy Bypass -File scripts\pack-logi-plugin.ps1 -Tag v0.3.0  # und hängt es ans Release
```

Das Paket landet in `integrations\logi-options\dist\`. Die CI kann das Plugin nicht bauen, weil
`PluginApi.dll` nur mit Logi Options+ kommt. Deshalb wird es lokal gepackt und hochgeladen.
Zum Hochladen nutzt das Skript denselben Gitea-Token wie `git push` (Git-Credential-Manager).

## Wie das Plugin mit Installify spricht

Installify öffnet beim Start die Named Pipe `\\.\pipe\installify-<windows-benutzer>`. Nur der
eigene Benutzer und SYSTEM haben Zugriff, Verbindungen über das Netzwerk sind gesperrt.
Über die Pipe laufen JSON-Zeilen:

```text
→ {"id":1,"method":"installUpdates"}
← {"id":1,"ok":true,"result":{"queued":3}}
→ {"id":2,"method":"subscribe"}
← {"id":2,"ok":true,"result":null}
← {"event":"jobFinished","jobId":7,"name":"Git","action":"upgrade","status":"succeeded"}
← {"event":"queueIdle","succeeded":3,"failed":0}
← {"event":"updatesChanged","count":0}
```

Methoden: `ping`, `show`, `status`, `checkUpdates`, `installUpdates`, `subscribe`.
Pipe-Name und Pfad der Exe stehen in `%LOCALAPPDATA%\de.noahbeck.installify\remote.json`.
Läuft Installify nicht, startet das Plugin es mit einem Schalter (`--show`,
`--check-updates`, `--install-updates`). Läuft es schon, reicht die Einzelinstanz-Sperre
den Schalter an die laufende Instanz weiter.

Das Protokoll ist in [`crates/installify-core/src/remote.rs`](../../crates/installify-core/src/remote.rs)
definiert und getestet, die Pipe in [`src-tauri/src/remote.rs`](../../src-tauri/src/remote.rs).
Ein späterer MCP-Server kann dieselbe Pipe nutzen. Neue Methoden (z. B. Suchen oder
Installieren per Paket-ID über `params`) kommen in `Method` und `remote::perform` dazu.

Zum Ausprobieren ohne Plugin (PowerShell, Installify muss laufen):

```powershell
$p = New-Object System.IO.Pipes.NamedPipeClientStream('.', "installify-$($env:USERNAME.ToLower())", 'InOut')
$p.Connect(2000); $w = New-Object System.IO.StreamWriter($p); $r = New-Object System.IO.StreamReader($p)
$w.AutoFlush = $true; $w.Write("{`"id`":1,`"method`":`"status`"}`n"); $r.ReadLine(); $p.Dispose()
```

## Fehlersuche

- Logs des Plugin Service: `%LOCALAPPDATA%\Logi\LogiPluginService\Logs\`. Dort stehen die
  Plugin-Meldungen und unter `messages\eventSources` die Haptik-Ereignisse.
- Keine Haptik: Die MX Master 4 muss in Logi Options+ verbunden sein. Haptik geht nur mit
  der MX Master 4.
- „Installify nicht erreichbar“: Prüfen, ob `remote.json` existiert und Installify läuft
  (Tray-Symbol).

## Quellen

- Logi Actions SDK, Doku: <https://logitech.github.io/actions-sdk-docs/>
- Haptik: <https://logitech.github.io/actions-sdk-docs/csharp/haptics/haptics-overview>,
  <https://logitech.github.io/actions-sdk-docs/csharp/haptics/haptics-getting-started>
- Offizielles Beispiel mit Haptik (Vorlage für dieses Gerüst):
  <https://github.com/Logitech/actions-sdk/tree/master/HapticsPlugin>
