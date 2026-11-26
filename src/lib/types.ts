// Spiegelt die Rust-Typen aus crates/installify-core (serde, camelCase).

export type Source = "winget" | "msstore" | "chocolatey" | "scoop";
export const ALL_SOURCES: Source[] = ["winget", "msstore", "chocolatey", "scoop"];

export type Action = "install" | "upgrade" | "uninstall";

export interface Package {
  id: string;
  name: string;
  version: string | null;
  source: Source;
  matched: string | null;
  /** Website, falls die Quelle sie in der Suche liefert (Scoop, Chocolatey). */
  homepage?: string | null;
  /** Icon-URL, falls die Quelle eins kennt (Chocolatey). */
  icon?: string | null;
  /** Downloads insgesamt (Chocolatey) – Hinweis auf Beliebtheit. */
  downloads?: number | null;
}

export interface InstalledPackage {
  id: string;
  name: string;
  version: string | null;
  available: string | null;
  source: Source | null;
}

export interface PackageDetails {
  id: string;
  name: string;
  version: string | null;
  publisher: string | null;
  publisherUrl: string | null;
  author: string | null;
  description: string | null;
  homepage: string | null;
  license: string | null;
  licenseUrl: string | null;
  releaseNotesUrl: string | null;
  tags: string[];
}

export interface SourceError {
  source: Source;
  message: string;
}

export interface SearchResult {
  packages: Package[];
  errors: SourceError[];
}

export type JobStatus = "queued" | "running" | "succeeded" | "failed" | "cancelled";

export interface JobRequest {
  packageId: string;
  name: string;
  source: Source | null;
  action: Action;
}

export interface Job extends JobRequest {
  id: number;
  status: JobStatus;
  progress: number | null;
  message: string | null;
  error: string | null;
  launchTarget: string | null;
}

export interface ProviderInfo {
  source: Source;
  available: boolean;
  needsAdmin: boolean;
  /** Empfohlene, aber fehlende Scoop-Buckets. */
  missingBuckets?: string[];
}

export interface Environment {
  elevated: boolean;
  platform: string;
  arch: string;
  version: string;
  /** Installify lief hier schon einmal (z. B. ältere Version). */
  returningUser: boolean;
  providers: ProviderInfo[];
}

export type ElevationMode = "ask" | "always" | "never";
export type Theme = "system" | "light" | "dark";
export type Language = "de" | "en";

export interface Settings {
  language: Language | null;
  theme: Theme;
  elevation: ElevationMode;
  autoLaunch: boolean;
  notifications: boolean;
  sources: Source[];
  /** Mit Windows im Hintergrund starten; Schließen versteckt nur das Fenster. */
  backgroundMode: boolean;
  /** Regelmäßig nach Updates suchen und Bescheid geben. */
  updateCheck: boolean;
  /** Zuletzt gestartete Version – für "Was ist neu". */
  lastSeenVersion?: string | null;
}

export const DEFAULT_SETTINGS: Settings = {
  language: null,
  theme: "system",
  elevation: "ask",
  autoLaunch: false,
  notifications: true,
  sources: [...ALL_SOURCES],
  backgroundMode: true,
  updateCheck: true,
  lastSeenVersion: null,
};

/** Eindeutiger Schlüssel eines Pakets über alle Quellen hinweg. */
export const packageKey = (p: { source: Source | null; id: string }) => `${p.source ?? "local"}:${p.id}`;
