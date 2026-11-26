// App-Icons: winget liefert keine Icons. Wir nutzen das Favicon der Website.
// Reihenfolge der Kandidaten:
//   1. bekannte Website (Katalog, früher nachgeschlagen oder aus der Suche)
//   2. Icon der Quelle (Chocolatey liefert eins)
//   3. geratene Website aus der winget-ID ("Google.Chrome.EXE" -> google.com)
// Ist die Website noch unbekannt, wird sie im Hintergrund über die Paketdetails
// nachgeschlagen und dauerhaft gemerkt. Das Icon wechselt dann zur richtigen Seite.

import { useSyncExternalStore } from "react";
import { getBackend } from "./api";
import { findCatalogApp } from "./catalog";
import type { Source } from "./types";

const STORAGE_KEY = "installify.domains";
/** Merker für "nachgeschlagen, aber keine brauchbare Website". */
const NONE = "";

function loadDomains(): Record<string, string> {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
  } catch {
    return {};
  }
}

let domains: Record<string, string> = loadDomains();
let version = 0;
const listeners = new Set<() => void>();

function changed() {
  version++;
  listeners.forEach((l) => l());
}

/** Rendert neu, sobald eine Website nachgeschlagen wurde. */
export function useIconVersion(): number {
  return useSyncExternalStore(
    (l) => {
      listeners.add(l);
      return () => listeners.delete(l);
    },
    () => version,
  );
}

export function domainFromUrl(url: string | null | undefined): string | null {
  if (!url) return null;
  try {
    const host = new URL(url).hostname.replace(/^www\./, "");
    // Code-Hoster liefern für jedes Projekt dasselbe Favicon.
    if (/(^|\.)(github\.com|github\.io|gitlab\.com|sourceforge\.net|codeberg\.org)$/.test(host)) return null;
    return host || null;
  } catch {
    return null;
  }
}

function store(packageId: string, domain: string) {
  if (domains[packageId] === domain) return;
  domains = { ...domains, [packageId]: domain };
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(domains));
  } catch {
    /* Speicher voll oder gesperrt – dann eben ohne Cache. */
  }
  changed();
}

/** Merkt sich die Website eines Pakets, damit Listen später das richtige Icon zeigen. */
export function rememberHomepage(packageId: string, homepage: string | null | undefined) {
  const d = domainFromUrl(homepage);
  if (d) store(packageId, d);
}

const favicon = (domain: string) => `https://icons.duckduckgo.com/ip3/${domain}.ico`;

const catalogDomain = (id: string) => findCatalogApp(id)?.domain;

/** IDs ohne Quelle (ARP\..., MSIX\...) und Store-Nummern taugen nicht zum Raten. */
const isWingetId = (id: string) => /^[A-Za-z0-9][\w-]*\.[\w.+-]+$/.test(id) && !/^[A-Z0-9]{12}$/.test(id);

function guessedDomain(id: string): string | null {
  if (!isWingetId(id)) return null;
  const publisher = id.split(".")[0].toLowerCase().replace(/[^a-z0-9-]/g, "");
  return publisher.length >= 2 ? `${publisher}.com` : null;
}

export interface IconHints {
  source?: Source | null;
  icon?: string | null;
  homepage?: string | null;
}

/** Icon-Adressen in der Reihenfolge, in der sie probiert werden. */
export function iconCandidates(packageId: string, hints: IconHints = {}): string[] {
  const out: string[] = [];
  const add = (url: string | null | undefined) => url && !out.includes(url) && out.push(url);
  const known = catalogDomain(packageId) ?? (domains[packageId] || undefined) ?? domainFromUrl(hints.homepage);
  if (known) add(favicon(known));
  if (hints.icon?.startsWith("https://")) add(hints.icon);
  if (domains[packageId] !== NONE && !known) {
    const guess = guessedDomain(packageId);
    if (guess) add(favicon(guess));
  }
  return out;
}

// ---- Website im Hintergrund nachschlagen ----------------------------------

const pending: { id: string; source: Source }[] = [];
const queued = new Set<string>();
let active = 0;
const MAX_PARALLEL = 2;

/** Ob für dieses Paket noch nachgeschlagen werden kann/muss. */
export function needsLookup(packageId: string, source: Source | null | undefined): boolean {
  return (
    (source === "winget" || source === "msstore" || (source == null && isWingetId(packageId))) &&
    catalogDomain(packageId) === undefined &&
    !(packageId in domains) &&
    !queued.has(packageId)
  );
}

export function lookupHomepage(packageId: string, source: Source | null | undefined) {
  if (!needsLookup(packageId, source)) return;
  queued.add(packageId);
  pending.push({ id: packageId, source: source ?? "winget" });
  pump();
}

function pump() {
  while (active < MAX_PARALLEL && pending.length > 0) {
    const { id, source } = pending.shift()!;
    active++;
    void getBackend()
      .then((b) => b.packageDetails(id, source))
      .then((d) => store(id, domainFromUrl(d?.homepage) ?? domainFromUrl(d?.publisherUrl) ?? NONE))
      .catch(() => store(id, NONE))
      .finally(() => {
        active--;
        pump();
      });
  }
}

/** Stabile Farbe aus dem Namen, für Buchstaben-Icons. */
export function colorFor(name: string): string {
  let h = 0;
  for (const c of name) h = (h * 31 + c.charCodeAt(0)) >>> 0;
  return `hsl(${h % 360} 65% 52%)`;
}

export function initials(name: string): string {
  const words = name.replace(/[^\p{L}\p{N} ]/gu, " ").trim().split(/\s+/).filter(Boolean);
  if (words.length === 0) return "?";
  if (words.length === 1) return words[0].slice(0, 2).toUpperCase();
  return (words[0][0] + words[1][0]).toUpperCase();
}

/** Nur für Tests. */
export function resetIconCache() {
  domains = {};
  queued.clear();
  pending.length = 0;
  changed();
}
