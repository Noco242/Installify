import { create } from "zustand";
import { getBackend } from "./api";
import { systemLanguage, translate, translateError, type TranslationKey } from "./i18n";
import {
  DEFAULT_SETTINGS,
  type Environment,
  type InstalledPackage,
  type Job,
  type JobRequest,
  type Language,
  type Package,
  type Settings,
  type Source,
  type SourceError,
  packageKey,
} from "./types";
import { isNewer, notesSince } from "./changelog";

export type View = "discover" | "search" | "installed" | "updates" | "downloads" | "settings";

export interface Toast {
  id: number;
  text: string;
  kind: "info" | "success" | "error";
  action?: { label: string; run: () => void };
}

export interface SearchFilter {
  /** Nur Apps, die es über diese Quelle gibt. */
  source: Source | "all";
  /** Treffer ausblenden, die nur über Stichwörter/Tags passen. */
  matchingOnly: boolean;
  hideInstalled: boolean;
  sort: "relevance" | "name";
}

export const DEFAULT_FILTER: SearchFilter = { source: "all", matchingOnly: true, hideInstalled: false, sort: "relevance" };

export interface DetailsTarget {
  name: string;
  /** Alle Quellen der App; mindestens eine. */
  options: Package[];
  /** Vorausgewählte Quelle. */
  chosen?: Source;
}

interface State {
  view: View;
  env: Environment | null;
  settings: Settings;
  language: Language;

  query: string;
  results: Package[];
  searchErrors: SourceError[];
  searching: boolean;
  /** Quellen, deren Ergebnisse noch ausstehen. */
  pendingSources: Source[];
  searchFilter: SearchFilter;
  /** Andere Quellen derselben App, je Auftrag (packageKey) – für "anders installieren". */
  alternatives: Record<string, Package[]>;
  whatsNewOpen: boolean;
  /** Mehrfachauswahl: App-Schlüssel -> gewählte Quelle (Paket). */
  selection: Record<string, Package>;

  installed: InstalledPackage[] | null;
  loadingInstalled: boolean;
  upgrades: InstalledPackage[] | null;
  loadingUpgrades: boolean;
  /** Installify sucht im Hintergrund nach Updates (Tray, Logi-Plugin …). */
  checkingUpgrades: boolean;

  jobs: Job[];
  details: DetailsTarget | null;
  toasts: Toast[];
  adminPromptOpen: boolean;

  t: (key: TranslationKey, vars?: Record<string, string | number>) => string;
  init: () => Promise<void>;
  setView: (v: View) => void;
  search: (q: string) => Promise<void>;
  setSearchFilter: (patch: Partial<SearchFilter>) => void;
  closeWhatsNew: () => void;
  toggleSelect: (key: string, p: Package) => void;
  setSelected: (key: string, p: Package) => void;
  clearSelection: () => void;
  enqueue: (reqs: JobRequest[]) => Promise<void>;
  install: (p: { id: string; name: string; source: Source }, alternatives?: Package[]) => Promise<void>;
  installSelection: () => Promise<void>;
  loadInstalled: (force?: boolean) => Promise<void>;
  loadUpgrades: (force?: boolean) => Promise<void>;
  updateSettings: (patch: Partial<Settings>) => Promise<void>;
  openDetails: (d: DetailsTarget | null) => void;
  toast: (text: string, kind?: Toast["kind"], action?: Toast["action"]) => void;
  dismissToast: (id: number) => void;
  setAdminPrompt: (open: boolean) => void;
  relaunchElevated: () => Promise<void>;
}

let toastId = 0;
let searchSeq = 0;
/** Verhindert doppelte Event-Listener (React StrictMode ruft Effekte zweimal auf). */
let initPromise: Promise<void> | null = null;

export const useStore = create<State>((set, get) => ({
  view: "discover",
  env: null,
  settings: DEFAULT_SETTINGS,
  language: systemLanguage(),

  query: "",
  results: [],
  searchErrors: [],
  searching: false,
  pendingSources: [],
  searchFilter: DEFAULT_FILTER,
  alternatives: {},
  whatsNewOpen: false,
  selection: {},

  installed: null,
  loadingInstalled: false,
  upgrades: null,
  loadingUpgrades: false,
  checkingUpgrades: false,

  jobs: [],
  details: null,
  toasts: [],
  adminPromptOpen: false,

  t: (key, vars) => translate(get().language, key, vars),

  init: () => (initPromise ??= initialize()),

  setView: (view) => set({ view }),

  search: async (q) => {
    const query = q.trim();
    set({ query: q });
    if (!query) {
      set({ results: [], searchErrors: [], searching: false, view: get().view === "search" ? "discover" : get().view });
      return;
    }
    const seq = ++searchSeq;
    const providers = get().env?.providers;
    const sources = get().settings.sources.filter(
      (s) => !providers || providers.some((p) => p.source === s && p.available),
    );
    set({ searching: true, view: "search", results: [], searchErrors: [], pendingSources: sources });
    const b = await getBackend();
    // Jede Quelle einzeln: schnelle Quellen (winget, Scoop) erscheinen sofort,
    // langsamere (Chocolatey) kommen dazu, sobald sie fertig sind.
    await Promise.all(
      sources.map(async (source) => {
        try {
          const r = await b.search(query, [source]);
          if (seq !== searchSeq) return;
          set((st) => ({
            results: rankResults([...st.results, ...r.packages], query),
            searchErrors: [...st.searchErrors, ...r.errors],
          }));
        } catch (e) {
          if (seq !== searchSeq) return;
          set((st) => ({ searchErrors: [...st.searchErrors, { source, message: String(e) }] }));
        } finally {
          if (seq === searchSeq) set((st) => ({ pendingSources: st.pendingSources.filter((x) => x !== source) }));
        }
      }),
    );
    if (seq === searchSeq) set({ searching: false });
  },

  setSearchFilter: (patch) => set({ searchFilter: { ...get().searchFilter, ...patch } }),

  closeWhatsNew: () => {
    set({ whatsNewOpen: false });
    const { env, settings } = get();
    if (env && !env.elevated && settings.elevation === "ask" && env.platform === "windows") set({ adminPromptOpen: true });
  },

  toggleSelect: (key, p) => {
    const selection = { ...get().selection };
    if (selection[key]) delete selection[key];
    else selection[key] = p;
    set({ selection });
  },
  setSelected: (key, p) => set({ selection: { ...get().selection, [key]: p } }),
  clearSelection: () => set({ selection: {} }),

  enqueue: async (reqs) => {
    if (reqs.length === 0) return;
    const b = await getBackend();
    const ids = await b.enqueue(reqs);
    const { t } = get();
    if (ids.length === 1) get().toast(t("toast.queued", { name: reqs[0].name }));
    else if (ids.length > 1) get().toast(t("toast.queuedMany", { count: ids.length }));
  },

  install: (p, alternatives) => {
    const others = (alternatives ?? []).filter((o) => o.source !== p.source);
    if (others.length > 0) set({ alternatives: { ...get().alternatives, [packageKey(p)]: others } });
    return get().enqueue([{ packageId: p.id, name: p.name, source: p.source, action: "install" }]);
  },

  installSelection: async () => {
    const items = Object.values(get().selection);
    set({ selection: {} });
    await get().enqueue(items.map((p) => ({ packageId: p.id, name: p.name, source: p.source, action: "install" })));
  },

  loadInstalled: async (force = false) => {
    if (get().loadingInstalled || (get().installed && !force)) return;
    set({ loadingInstalled: true });
    const b = await getBackend();
    try {
      set({ installed: await b.listInstalled() });
    } finally {
      set({ loadingInstalled: false });
    }
  },

  loadUpgrades: async (force = false) => {
    if (get().loadingUpgrades || (get().upgrades && !force)) return;
    set({ loadingUpgrades: true });
    const b = await getBackend();
    try {
      set({ upgrades: await b.listUpgrades() });
    } finally {
      set({ loadingUpgrades: false });
    }
  },

  updateSettings: async (patch) => {
    const settings = { ...get().settings, ...patch };
    const language = settings.language ?? systemLanguage();
    set({ settings, language });
    const b = await getBackend();
    await b.saveSettings(settings);
    if (patch.language !== undefined) void b.setUiLanguage(language);
  },

  openDetails: (details) => set({ details }),

  toast: (text, kind = "info", action) => {
    const id = ++toastId;
    set({ toasts: [...get().toasts, { id, text, kind, action }].slice(-4) });
    setTimeout(() => get().dismissToast(id), action ? 9000 : 4500);
  },
  dismissToast: (id) => set({ toasts: get().toasts.filter((t) => t.id !== id) }),

  setAdminPrompt: (adminPromptOpen) => set({ adminPromptOpen }),

  relaunchElevated: async () => {
    const b = await getBackend();
    if (get().jobs.some((j) => j.status === "running")) {
      get().toast(get().t("admin.busy"), "error");
      return;
    }
    const ok = await b.relaunchElevated();
    if (!ok) get().toast(get().t("admin.denied"), "error");
  },
}));


async function initialize() {
  const set = useStore.setState;
  const get = useStore.getState;
  const b = await getBackend();
  const [env, settings, jobs] = await Promise.all([b.getEnvironment(), b.getSettings(), b.getJobs()]);
  const language = settings.language ?? systemLanguage();
  set({ env, settings, jobs, language });
  void b.setUiLanguage(language);

  let previous = new Map(jobs.map((j) => [j.id, j.status]));
  await b.onJobsChanged((next) => {
    // Abgeschlossene Aufträge melden und die Listen auffrischen.
    for (const job of next) {
      const before = previous.get(job.id);
      if (before === job.status || (before !== "running" && before !== "queued" && before !== undefined)) continue;
      if (job.status === "succeeded") onJobSucceeded(job);
      if (job.status === "failed") onJobFailed(job);
    }
    previous = new Map(next.map((j) => [j.id, j.status]));
    set({ jobs: next });
  });
  await b.onUpgradesChanged((upgrades) => set({ upgrades }));
  await b.onUpgradesChecking((checking) => set({ checkingUpgrades: checking }));
  await b.onProvidersChanged((providers) => {
    const current = get().env;
    if (current) set({ env: { ...current, providers } });
  });
  // Anbieter werden im Hintergrund erkannt; einmal nachladen.
  setTimeout(async () => {
    const fresh = await b.getEnvironment();
    set({ env: fresh });
  }, 1500);

  // "Was ist neu" nach einem Update; die Admin-Frage kommt danach.
  const lastSeen = settings.lastSeenVersion ?? null;
  const showNews = (lastSeen !== null || env.returningUser) && isNewer(env.version, lastSeen) && notesSince(lastSeen, env.version).length > 0;
  if (lastSeen !== env.version) void get().updateSettings({ lastSeenVersion: env.version });
  if (showNews) set({ whatsNewOpen: true });
  else if (!env.elevated && settings.elevation === "ask" && env.platform === "windows") {
    set({ adminPromptOpen: true });
  }
}

function onJobSucceeded(job: Job) {
  const { t, toast } = useStore.getState();
  const key = `jobs.done.${job.action}` as TranslationKey;
  const launch = job.launchTarget;
  toast(
    t(key, { name: job.name }),
    "success",
    launch
      ? {
          label: t("action.open"),
          run: () => void getBackend().then((b) => b.launchApp(launch)),
        }
      : undefined,
  );
  // Listen sind jetzt veraltet.
  const s = useStore.getState();
  if (s.installed) void s.loadInstalled(true);
  if (s.upgrades) void s.loadUpgrades(true);
}

function onJobFailed(job: Job) {
  const { t, toast, language, alternatives, install } = useStore.getState();
  toast(t("jobs.failed", { name: job.name, error: translateError(language, job.error) }), "error");
  // Gibt es die App auch woanders? Dann direkt anbieten.
  const alt = job.action === "install" && job.source ? alternatives[packageKey({ source: job.source, id: job.packageId })]?.[0] : undefined;
  if (alt && job.source) {
    const vars = { source: t(`source.${job.source}`), alternative: t(`source.${alt.source}`) };
    const note = job.source === "scoop" ? ` ${t("jobs.alternativeNotPortable", vars)}` : "";
    toast(t("jobs.alternativeHint", vars) + note, "info", {
      label: t("jobs.tryAlternative", { source: t(`source.${alt.source}`) }),
      run: () => void install({ id: alt.id, name: job.name, source: alt.source }),
    });
  }
}

const SOURCE_RANK: Record<Source, number> = { winget: 0, msstore: 1, scoop: 2, chocolatey: 3 };

/** Sortiert Treffer: exakte Namenstreffer zuerst, dann nach Quelle. */
export function rankResults(packages: Package[], query: string): Package[] {
  const q = query.toLowerCase();
  const score = (p: Package) => {
    const name = p.name.toLowerCase();
    const id = p.id.toLowerCase();
    if (name === q || id.endsWith(`.${q}`) || id === q) return 0;
    if (name.startsWith(q)) return 1;
    if (p.matched?.toLowerCase().startsWith("moniker")) return 1;
    if (name.includes(q)) return 2;
    return 3;
  };
  return packages
    .map((p, i) => ({ p, i, s: score(p) }))
    .sort((a, b) => a.s - b.s || SOURCE_RANK[a.p.source] - SOURCE_RANK[b.p.source] || a.i - b.i)
    .map((x) => x.p);
}

/** Status eines Pakets in der Warteschlange (für Buttons auf Karten). */
export function jobFor(jobs: Job[], source: Source | null, id: string): Job | undefined {
  for (let i = jobs.length - 1; i >= 0; i--) {
    const j = jobs[i];
    if (j.packageId === id && j.source === source) return j;
  }
  return undefined;
}
