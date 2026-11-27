// Schnittstelle zum Rust-Backend. Läuft die Oberfläche ohne Tauri (im Browser
// mit `npm run dev` oder in Tests), springt ein Mock-Backend ein.

import type {
  Environment,
  InstalledPackage,
  Job,
  JobRequest,
  PackageDetails,
  ProviderInfo,
  SearchResult,
  Settings,
  Source,
} from "./types";
import { createMockBackend } from "./mock";

export interface Backend {
  getEnvironment(): Promise<Environment>;
  refreshProviders(): Promise<void>;
  search(query: string, sources: Source[]): Promise<SearchResult>;
  packageDetails(id: string, source: Source): Promise<PackageDetails | null>;
  listInstalled(): Promise<InstalledPackage[]>;
  listUpgrades(): Promise<InstalledPackage[]>;
  enqueue(requests: JobRequest[]): Promise<number[]>;
  getJobs(): Promise<Job[]>;
  cancelJob(id: number): Promise<void>;
  retryJob(id: number): Promise<void>;
  clearFinished(): Promise<void>;
  findLaunchTarget(name: string, packageId: string): Promise<string | null>;
  launchApp(appId: string): Promise<void>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<void>;
  setUiLanguage(language: string): Promise<void>;
  relaunchElevated(): Promise<boolean>;
  openUrl(url: string): Promise<void>;
  /** Öffnet ein winget-Installationsprotokoll. */
  openLog(path: string): Promise<void>;
  onJobsChanged(cb: (jobs: Job[]) => void): Promise<() => void>;
  onProvidersChanged(cb: (providers: ProviderInfo[]) => void): Promise<() => void>;
  /** Die Hintergrund-Prüfung hat neue Update-Infos. */
  onUpgradesChanged(cb: (upgrades: InstalledPackage[]) => void): Promise<() => void>;
  /** Eine Hintergrund-Suche nach Updates (Tray, Logi-Plugin …) beginnt oder endet. */
  onUpgradesChecking(cb: (checking: boolean) => void): Promise<() => void>;
}

export const isTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function createTauriBackend(): Promise<Backend> {
  const { invoke } = await import("@tauri-apps/api/core");
  const { listen } = await import("@tauri-apps/api/event");
  const { openUrl } = await import("@tauri-apps/plugin-opener");
  return {
    getEnvironment: () => invoke("get_environment"),
    refreshProviders: () => invoke("refresh_providers"),
    search: (query, sources) => invoke("search", { query, sources }),
    packageDetails: (id, source) => invoke("package_details", { id, source }),
    listInstalled: () => invoke("list_installed"),
    listUpgrades: () => invoke("list_upgrades"),
    enqueue: (requests) => invoke("enqueue", { requests }),
    getJobs: () => invoke("get_jobs"),
    cancelJob: (id) => invoke("cancel_job", { id }),
    retryJob: (id) => invoke("retry_job", { id }),
    clearFinished: () => invoke("clear_finished"),
    findLaunchTarget: (name, packageId) => invoke("find_launch_target", { name, packageId }),
    launchApp: (appId) => invoke("launch_app", { appId }),
    getSettings: () => invoke("get_settings"),
    saveSettings: (settings) => invoke("save_settings", { settings }),
    setUiLanguage: (language) => invoke("set_ui_language", { language }),
    relaunchElevated: () => invoke("relaunch_elevated"),
    openUrl: (url) => openUrl(url),
    openLog: (path) => invoke("open_log", { path }),
    onJobsChanged: (cb) => listen<Job[]>("jobs-changed", (e) => cb(e.payload)),
    onProvidersChanged: (cb) => listen<ProviderInfo[]>("providers-changed", (e) => cb(e.payload)),
    onUpgradesChanged: (cb) => listen<InstalledPackage[]>("upgrades-changed", (e) => cb(e.payload)),
    onUpgradesChecking: (cb) => listen<boolean>("upgrades-checking", (e) => cb(e.payload)),
  };
}

let backend: Promise<Backend> | null = null;

export function getBackend(): Promise<Backend> {
  backend ??= isTauri() ? createTauriBackend() : Promise.resolve(createMockBackend());
  return backend;
}

/** Nur für Tests: eigenes Backend einsetzen. */
export function setBackend(b: Backend) {
  backend = Promise.resolve(b);
}
