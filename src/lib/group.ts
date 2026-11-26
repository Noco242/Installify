// Fasst Suchtreffer derselben App aus verschiedenen Quellen zu einer Karte zusammen.
// Beispiel: winget "Git.Git", Chocolatey "git" und Scoop "main/git" werden eine App "Git",
// in der man auswählt, worüber installiert wird.

import { findCatalogApp } from "./catalog";
import { packageKey, type InstalledPackage, type Package, type Source } from "./types";

export interface AppGroup {
  key: string;
  name: string;
  /** Alle Quellen, sortiert nach Vorliebe (winget zuerst). */
  options: Package[];
}

export const SOURCE_ORDER: Record<Source, number> = { winget: 0, msstore: 1, scoop: 2, chocolatey: 3 };

/** Ist die App installiert? Per ID – oder per Name, wenn winget das Programm
 *  keiner Quelle zuordnen konnte (z. B. Discord als "ARP\User\Arm64\Discord"). */
export function isInstalled(installed: InstalledPackage[] | null, id: string, source: Source, name: string): boolean {
  if (!installed) return false;
  const lid = id.toLowerCase();
  const n = norm(name);
  return installed.some(
    (p) =>
      (p.id.toLowerCase() === lid && (p.source === source || p.source === null)) ||
      (p.source === null && n.length >= 3 && norm(p.name) === n),
  );
}

/** Kleinbuchstaben, nur Buchstaben und Ziffern. Klammerzusätze bleiben erhalten,
 *  damit z. B. Sprachvarianten "Firefox (ach)" eigene Einträge bleiben. */
const norm = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");
export const normalize = norm;

// ---- Vertrauen und Relevanz -------------------------------------------------

/** Ab so vielen Chocolatey-Downloads gilt eine App als verbreitet. */
const POPULAR_DOWNLOADS = 100_000;

export interface Trust {
  /** Steht auf der Startseite – Paket-ID von uns geprüft. */
  recommended: boolean;
  /** Viel heruntergeladen oder von mehreren unabhängigen Quellen paketiert. */
  popular: boolean;
  downloads: number | null;
  sources: number;
}

export function trustOf(app: AppGroup): Trust {
  const downloads = Math.max(0, ...app.options.map((o) => o.downloads ?? 0)) || null;
  const sources = new Set(app.options.map((o) => o.source)).size;
  return {
    recommended: app.options.some((o) => o.source === "winget" && findCatalogApp(o.id) !== undefined),
    popular: (downloads ?? 0) >= POPULAR_DOWNLOADS || sources >= 3,
    downloads,
    sources,
  };
}

/** 0 = Name passt genau, 1 = beginnt damit, 2 = enthält ihn, 3 = nur Stichwort. */
export function nameScore(app: AppGroup, query: string): number {
  const q = norm(query);
  let best = 3;
  for (const o of app.options) {
    for (const k of [norm(o.name), ...matchKeys(o)]) {
      if (k === q) return 0;
      if (k.startsWith(q)) best = Math.min(best, 1);
      else if (k.includes(q)) best = Math.min(best, 2);
    }
  }
  return best;
}

/** Sortiert Apps: passender Name zuerst, bei Gleichstand vertrauenswürdige zuerst. */
export function rankApps(apps: AppGroup[], query: string): AppGroup[] {
  const trustScore = (a: AppGroup) => {
    const t = trustOf(a);
    return (t.recommended ? 4 : 0) + (t.popular ? 2 : 0) + Math.min(t.sources, 4) * 0.25;
  };
  return apps
    .map((a, i) => ({ a, i, n: nameScore(a, query), t: trustScore(a) }))
    .sort((x, y) => x.n - y.n || y.t - x.t || x.i - y.i)
    .map((x) => x.a);
}

/** Schlüssel, über die zwei Pakete als dieselbe App gelten. */
export function matchKeys(p: Package): string[] {
  const keys = new Set<string>([norm(p.name)]);
  // Letzter Teil der ID: "Mozilla.Firefox" -> "firefox", "main/git" -> "git".
  // Store-IDs (9NCBCSZSJRSB) sind nichtssagend und zählen nicht.
  if (p.source === "chocolatey") {
    // "discord.install" / "vlc.portable" sind Varianten von "discord" / "vlc".
    keys.add(norm(p.id.replace(/\.(install|portable)$/i, "")));
  } else if (p.source !== "msstore") {
    const tail = p.id.split(/[./]/).pop() ?? "";
    keys.add(norm(tail));
  }
  return [...keys].filter((k) => k.length >= 3);
}

/** Icon-Hinweise einer App: erste Quelle, plus Icon/Website, falls eine Quelle sie kennt. */
export function iconHints(options: Package[]): { source: Source; icon?: string | null; homepage?: string | null } {
  return {
    source: options[0].source,
    icon: options.find((o) => o.icon)?.icon ?? null,
    homepage: options.find((o) => o.homepage)?.homepage ?? null,
  };
}

export function groupPackages(packages: Package[]): AppGroup[] {
  const groups: { keys: Set<string>; options: Package[] }[] = [];
  const byKey = new Map<string, number>();

  for (const p of packages) {
    const keys = matchKeys(p);
    // Gruppe suchen, die einen Schlüssel teilt und diese Quelle noch nicht hat.
    const idx = keys
      .map((k) => byKey.get(k))
      .find((i) => i !== undefined && !groups[i].options.some((o) => o.source === p.source));
    if (idx === undefined) {
      groups.push({ keys: new Set(keys), options: [p] });
      keys.forEach((k) => byKey.has(k) || byKey.set(k, groups.length - 1));
    } else {
      groups[idx].options.push(p);
      keys.forEach((k) => {
        groups[idx].keys.add(k);
        if (!byKey.has(k)) byKey.set(k, idx);
      });
    }
  }

  return groups.map((g) => {
    const options = [...g.options].sort((a, b) => SOURCE_ORDER[a.source] - SOURCE_ORDER[b.source]);
    // Anzeigename: der "schönste" – winget/Store haben echte Namen, Chocolatey nur IDs.
    const named = options.find((o) => o.source === "winget" || o.source === "msstore") ?? options[0];
    return { key: packageKey(options[0]), name: named.name, options };
  });
}
