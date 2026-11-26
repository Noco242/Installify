// Startseite: Die Katalog-Apps sind winget-Pakete. Im Hintergrund wird nachgesehen,
// ob es dieselbe App auch bei Scoop oder Chocolatey gibt; dann bietet die Karte
// diese Quellen ebenfalls an. Ergebnisse werden eine Woche lang gemerkt.

import { useEffect, useSyncExternalStore } from "react";
import { getBackend } from "./api";
import { matchKeys, type AppGroup } from "./group";
import { useStore } from "./store";
import type { Package, Source } from "./types";

const STORAGE_KEY = "installify.alternatives";
const TTL_MS = 7 * 24 * 3600 * 1000;
const EXTRA_SOURCES: Source[] = ["scoop", "chocolatey"];

type Entry = { at: number; sources: Source[]; options: Package[] };

function load(): Record<string, Entry> {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
  } catch {
    return {};
  }
}

let cache: Record<string, Entry> = load();
let version = 0;
const listeners = new Set<() => void>();
const queue: { app: AppGroup; sources: Source[] }[] = [];
const queued = new Set<string>();
let active = 0;

function save(key: string, entry: Entry) {
  cache = { ...cache, [key]: entry };
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(cache));
  } catch {
    /* egal */
  }
  version++;
  listeners.forEach((l) => l());
}

/** Wählt aus Suchtreffern die, die dieselbe App sind (gleicher Name oder ID-Kern). */
export function pickAlternatives(app: AppGroup, found: Package[]): Package[] {
  const keys = new Set(app.options.flatMap(matchKeys));
  const out: Package[] = [];
  for (const p of found) {
    if (out.some((o) => o.source === p.source) || app.options.some((o) => o.source === p.source)) continue;
    if (matchKeys(p).some((k) => keys.has(k))) out.push(p);
  }
  return out;
}

async function lookup(app: AppGroup, sources: Source[]) {
  const b = await getBackend();
  const base = app.options[0];
  const tail = base.id.split(".").pop() ?? app.name;
  const found: Package[] = [];
  for (const source of sources) {
    // Scoop sucht in Dateinamen ("firefox"), Chocolatey auch in Titeln ("Mozilla Firefox").
    const term = source === "scoop" ? tail : app.name;
    try {
      found.push(...(await b.search(term, [source])).packages);
    } catch {
      /* Quelle gerade nicht erreichbar – nächstes Mal wieder */
      return;
    }
  }
  save(app.key, { at: Date.now(), sources, options: pickAlternatives(app, found) });
}

function pump() {
  while (active < 2 && queue.length > 0) {
    const { app, sources } = queue.shift()!;
    active++;
    void lookup(app, sources).finally(() => {
      active--;
      queued.delete(app.key);
      pump();
    });
  }
}

function fresh(key: string, sources: Source[]): Entry | undefined {
  const e = cache[key];
  if (!e || Date.now() - e.at > TTL_MS) return undefined;
  // Neue Quelle eingerichtet? Dann neu suchen.
  return sources.every((s) => e.sources.includes(s)) ? e : undefined;
}

/** Die App, ergänzt um Scoop/Chocolatey, sobald bekannt. */
export function useAlternatives(app: AppGroup): AppGroup {
  useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => version,
  );
  const providers = useStore((s) => s.env?.providers);
  const enabled = useStore((s) => s.settings.sources);
  const sources = EXTRA_SOURCES.filter(
    (s) => enabled.includes(s) && providers?.some((p) => p.source === s && p.available),
  );
  const sourcesKey = sources.join(",");

  useEffect(() => {
    if (sources.length === 0 || fresh(app.key, sources) || queued.has(app.key)) return;
    queued.add(app.key);
    queue.push({ app, sources });
    pump();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [app.key, sourcesKey]);

  const entry = fresh(app.key, sources) ?? cache[app.key];
  const extra = (entry?.options ?? []).filter((o) => sources.includes(o.source));
  return extra.length > 0 ? { ...app, options: [...app.options, ...extra] } : app;
}
