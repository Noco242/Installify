// App-Icons: winget liefert keine Icons. Wir nutzen das Favicon der Website
// (bekannt aus dem Katalog oder aus den Paketdetails) und sonst ein farbiges
// Buchstaben-Icon.

import { catalogApp } from "./catalog";

const STORAGE_KEY = "installify.domains";

function loadDomains(): Record<string, string> {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}");
  } catch {
    return {};
  }
}

let domains: Record<string, string> = loadDomains();

export function domainFromUrl(url: string | null | undefined): string | null {
  if (!url) return null;
  try {
    const host = new URL(url).hostname.replace(/^www\./, "");
    // Code-Hoster liefern für jedes Projekt dasselbe Favicon.
    if (/(^|\.)(github\.com|gitlab\.com|sourceforge\.net|codeberg\.org)$/.test(host)) return null;
    return host || null;
  } catch {
    return null;
  }
}

/** Merkt sich die Website eines Pakets, damit Listen später das richtige Icon zeigen. */
export function rememberHomepage(packageId: string, homepage: string | null | undefined) {
  const d = domainFromUrl(homepage);
  if (!d || domains[packageId] === d) return;
  domains = { ...domains, [packageId]: d };
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(domains));
  } catch {
    /* Speicher voll oder gesperrt – dann eben ohne Cache. */
  }
}

export function iconUrl(packageId: string): string | null {
  const domain = catalogApp(packageId)?.domain ?? domains[packageId];
  return domain ? `https://icons.duckduckgo.com/ip3/${domain}.ico` : null;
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
