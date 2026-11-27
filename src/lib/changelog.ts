// "Was ist neu": wird nach einem Update beim ersten Start angezeigt.
// Neue Versionen oben anfügen.

export interface ReleaseNotes {
  version: string;
  de: string[];
  en: string[];
}

export const CHANGELOG: ReleaseNotes[] = [
  {
    version: "0.3.0",
    de: [
      "Neues Plugin für Logi Options+: „Installify öffnen“, „Nach Updates suchen“ und „Alle Updates installieren“ liegen im Actions Ring oder auf einer Maustaste. Die MX Master 4 meldet per Vibration, wenn Updates fertig sind, fehlschlagen oder neue gefunden wurden. Download am Release auf Gitea.",
      "Andere Programme können Installify jetzt fernsteuern (lokal und nur für den eigenen Benutzer), z. B. per installify.exe --install-updates.",
      "Die Updates-Seite zeigt an, wenn Installify im Hintergrund nach Updates sucht.",
    ],
    en: [
      "New Logi Options+ plugin: “Open Installify”, “Check for updates” and “Install all updates” on the Actions Ring or a mouse button. The MX Master 4 vibrates when updates finish, fail or new ones are found. Download it from the release on Gitea.",
      "Other programs can now control Installify (locally and only for your own user), e.g. installify.exe --install-updates.",
      "The updates page shows when Installify is checking for updates in the background.",
    ],
  },
  {
    version: "0.2.0",
    de: [
      "Deutlich schnellere Suche: Ergebnisse erscheinen pro Quelle, sobald sie da sind. Scoop sucht jetzt in Millisekunden, Chocolatey über die Web-API.",
      "Filter in der Suche: nach Quelle, nur passende Namen, Installierte ausblenden, Sortierung.",
      "Auf der Startseite zeigt Installify jetzt auch Scoop und Chocolatey als Installationsweg an.",
      "Viel mehr echte App-Icons, auch bei Updates und Downloads.",
      "Programme wie Discord werden als installiert erkannt, auch wenn winget sie keiner Quelle zuordnet.",
      "Schlägt eine Installation fehl, bietet Installify eine andere Quelle an.",
      "Scoop: Der Bucket „extras“ lässt sich in den Einstellungen mit einem Klick einrichten.",
      "Die Fortschrittsanzeige auf den Karten überdeckt nichts mehr.",
      "Hintergrundmodus: Installify startet mit Windows, sitzt als Symbol in der Taskleiste, sucht regelmäßig nach Updates und meldet sich. Updates lassen sich direkt über das Symbol installieren.",
      "Verständlichere Fehler bei Updates, mit Knöpfen für Protokoll, Website oder „Neu installieren“.",
    ],
    en: [
      "Much faster search: results appear per source as soon as they arrive. Scoop now searches in milliseconds, Chocolatey via its web API.",
      "Search filters: by source, matching names only, hide installed, sorting.",
      "The home page now offers Scoop and Chocolatey as install options too.",
      "Many more real app icons, also in updates and downloads.",
      "Apps like Discord are detected as installed even when winget can't match them to a source.",
      "If an install fails, Installify offers another source.",
      "Scoop: set up the “extras” bucket with one click in settings.",
      "The progress indicator on cards no longer covers anything.",
      "Background mode: Installify starts with Windows, lives in the taskbar, checks for updates regularly and lets you know. Install them right from the icon.",
      "Clearer update errors, with buttons for the log, the website or “Reinstall”.",
    ],
  },
];

/** Vergleicht Versionen wie "0.10.2" numerisch. */
export function compareVersions(a: string, b: string): number {
  const pa = a.split(/[.+-]/).map((x) => parseInt(x, 10) || 0);
  const pb = b.split(/[.+-]/).map((x) => parseInt(x, 10) || 0);
  for (let i = 0; i < Math.max(pa.length, pb.length); i++) {
    const d = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (d !== 0) return Math.sign(d);
  }
  return 0;
}

export function isNewer(current: string, lastSeen: string | null): boolean {
  return lastSeen === null || compareVersions(current, lastSeen) > 0;
}

/** Alle Einträge nach `lastSeen` bis einschließlich `current`, neueste zuerst. */
export function notesSince(lastSeen: string | null, current: string): ReleaseNotes[] {
  return CHANGELOG.filter(
    (n) => compareVersions(n.version, current) <= 0 && (lastSeen === null || compareVersions(n.version, lastSeen) > 0),
  );
}
