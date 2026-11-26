// Fasst Suchtreffer derselben App aus verschiedenen Quellen zu einer Karte zusammen.
// Beispiel: winget "Git.Git", Chocolatey "git" und Scoop "main/git" werden eine App "Git",
// in der man auswählt, worüber installiert wird.

import { packageKey, type Package, type Source } from "./types";

export interface AppGroup {
  key: string;
  name: string;
  /** Alle Quellen, sortiert nach Vorliebe (winget zuerst). */
  options: Package[];
}

export const SOURCE_ORDER: Record<Source, number> = { winget: 0, msstore: 1, scoop: 2, chocolatey: 3 };

/** Kleinbuchstaben, nur Buchstaben und Ziffern. Klammerzusätze bleiben erhalten,
 *  damit z. B. Sprachvarianten "Firefox (ach)" eigene Einträge bleiben. */
const norm = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{N}]/gu, "");

/** Schlüssel, über die zwei Pakete als dieselbe App gelten. */
export function matchKeys(p: Package): string[] {
  const keys = new Set<string>([norm(p.name)]);
  // Letzter Teil der ID: "Mozilla.Firefox" -> "firefox", "main/git" -> "git".
  // Store-IDs (9NCBCSZSJRSB) sind nichtssagend und zählen nicht.
  if (p.source !== "msstore") {
    const tail = p.id.split(/[./]/).pop() ?? "";
    keys.add(norm(tail));
  }
  return [...keys].filter((k) => k.length >= 3);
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
