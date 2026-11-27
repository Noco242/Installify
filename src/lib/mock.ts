// Mock-Backend für die Entwicklung im Browser und für Tests.
// Simuliert Suche, Installationen mit Fortschritt und Updates.

import type { Backend } from "./api";
import type { InstalledPackage, Job, JobRequest, Package, ProviderInfo, Settings } from "./types";
import { DEFAULT_SETTINGS } from "./types";

const SAMPLE: Package[] = [
  { id: "Mozilla.Firefox", name: "Mozilla Firefox", version: "160.0.1", source: "winget", matched: "Moniker: firefox" },
  { id: "VideoLAN.VLC", name: "VLC media player", version: "3.0.24", source: "winget", matched: null },
  { id: "Microsoft.VisualStudioCode", name: "Microsoft Visual Studio Code", version: "1.106.0", source: "winget", matched: null },
  { id: "9NCBCSZSJRSB", name: "Spotify - Music and Podcasts", version: null, source: "msstore", matched: null },
  { id: "Git.Git", name: "Git", version: "2.47.1", source: "winget", matched: "Moniker: git" },
  { id: "git", name: "git", version: "2.47.0", source: "chocolatey", matched: null },
  { id: "main/git", name: "git", version: "2.46.2", source: "scoop", matched: null },
  { id: "7zip.7zip", name: "7-Zip", version: "25.01", source: "winget", matched: null },
  { id: "Discord.Discord", name: "Discord", version: "1.0.9200", source: "winget", matched: null },
];

export function createMockBackend(opts: { delayMs?: number; stepMs?: number } = {}): Backend {
  const delay = opts.delayMs ?? 250;
  const step = opts.stepMs ?? 300;
  const wait = <T>(v: T) => new Promise<T>((r) => setTimeout(() => r(v), delay));

  let settings: Settings = { ...DEFAULT_SETTINGS };
  let jobs: Job[] = [];
  let nextId = 0;
  let installed: InstalledPackage[] = [
    { id: "Git.Git", name: "Git", version: "2.45.0", available: "2.47.1", source: "winget" },
    { id: "Microsoft.PowerToys", name: "PowerToys", version: "0.95.0", available: null, source: "winget" },
    { id: "MSIX\\Contoso.App", name: "Contoso App", version: "1.0", available: null, source: null },
  ];
  const jobListeners = new Set<(j: Job[]) => void>();
  const emit = () => jobListeners.forEach((cb) => cb(jobs.map((j) => ({ ...j }))));
  let running = false;

  const providers: ProviderInfo[] = [
    { source: "winget", available: true, needsAdmin: false },
    { source: "msstore", available: true, needsAdmin: false },
    { source: "chocolatey", available: true, needsAdmin: true },
    { source: "scoop", available: true, needsAdmin: false, missingBuckets: ["extras"] },
  ];

  const pump = () => {
    if (running) return;
    const job = jobs.find((j) => j.status === "queued");
    if (!job) return;
    running = true;
    job.status = "running";
    job.progress = 0;
    emit();
    const timer = setInterval(() => {
      if (job.status !== "running") {
        clearInterval(timer);
        running = false;
        pump();
        return;
      }
      job.progress = Math.min(1, (job.progress ?? 0) + 0.25);
      job.message = job.progress < 1 ? "Download…" : null;
      if (job.progress >= 1) {
        clearInterval(timer);
        job.status = job.packageId.includes("fail") ? "failed" : "succeeded";
        job.error = job.status === "failed" ? "code:not_found" : null;
        job.launchTarget = job.status === "succeeded" && job.action !== "uninstall" ? `mock!${job.packageId}` : null;
        if (job.status === "succeeded") {
          if (job.action === "uninstall") installed = installed.filter((p) => p.id !== job.packageId);
          else if (job.action === "upgrade")
            installed = installed.map((p) => (p.id === job.packageId ? { ...p, version: p.available, available: null } : p));
          else if (!installed.some((p) => p.id === job.packageId))
            installed = [...installed, { id: job.packageId, name: job.name, version: "1.0", available: null, source: job.source }];
        }
        running = false;
        emit();
        pump();
        return;
      }
      emit();
    }, step);
  };

  return {
    getEnvironment: () =>
      wait({ elevated: false, platform: "windows", arch: "x86_64", version: "0.2.0", returningUser: false, providers }),
    refreshProviders: () => wait(undefined),
    search: (query, sources) => {
      const q = query.toLowerCase();
      return wait({
        packages: SAMPLE.filter(
          (p) => sources.includes(p.source) && (p.name.toLowerCase().includes(q) || p.id.toLowerCase().includes(q)),
        ),
        errors: [],
      });
    },
    packageDetails: (id, source) => {
      const p = SAMPLE.find((s) => s.id === id && s.source === source);
      return wait(
        p
          ? {
              id,
              name: p.name,
              version: p.version,
              publisher: id.split(".")[0],
              publisherUrl: null,
              author: null,
              description: `${p.name} – Beispielbeschreibung aus dem Mock-Backend.`,
              homepage: "https://example.com",
              license: "MIT",
              licenseUrl: null,
              releaseNotesUrl: null,
              tags: ["demo"],
            }
          : null,
      );
    },
    listInstalled: () => wait([...installed]),
    listUpgrades: () => wait(installed.filter((p) => p.available)),
    enqueue: (requests: JobRequest[]) => {
      const ids: number[] = [];
      for (const r of requests) {
        const dup = jobs.some(
          (j) =>
            (j.status === "queued" || j.status === "running") &&
            j.packageId === r.packageId &&
            j.source === r.source &&
            j.action === r.action,
        );
        if (dup) continue;
        const id = ++nextId;
        jobs.push({ ...r, id, status: "queued", progress: null, message: null, error: null, launchTarget: null });
        ids.push(id);
      }
      emit();
      pump();
      return wait(ids);
    },
    getJobs: () => wait(jobs.map((j) => ({ ...j }))),
    cancelJob: async (id) => {
      const j = jobs.find((x) => x.id === id);
      if (j && (j.status === "queued" || j.status === "running")) j.status = "cancelled";
      emit();
    },
    retryJob: async (id) => {
      const j = jobs.find((x) => x.id === id);
      if (j && (j.status === "failed" || j.status === "cancelled")) {
        Object.assign(j, { status: "queued", progress: null, error: null, message: null });
        emit();
        pump();
      }
    },
    clearFinished: async () => {
      jobs = jobs.filter((j) => j.status === "queued" || j.status === "running");
      emit();
    },
    findLaunchTarget: (_name, packageId) => wait(`mock!${packageId}`),
    launchApp: () => wait(undefined),
    getSettings: () => wait({ ...settings }),
    saveSettings: async (s) => {
      settings = { ...s };
    },
    setUiLanguage: async () => {},
    relaunchElevated: () => wait(false),
    openUrl: async (url) => {
      window.open(url, "_blank", "noopener");
    },
    onJobsChanged: async (cb) => {
      jobListeners.add(cb);
      return () => jobListeners.delete(cb);
    },
    onProvidersChanged: async () => () => {},
    onUpgradesChanged: async () => () => {},
    onUpgradesChecking: async () => () => {},
    openLog: async () => {},
  };
}
