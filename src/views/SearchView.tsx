import { AlertTriangle, SearchX } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { EmptyState, Spinner } from "../components/common";
import { PackageCard } from "../components/PackageCard";
import { useStore, type SearchFilter } from "../lib/store";
import { groupPackages, isInstalled, normalize, rankApps, type AppGroup } from "../lib/group";
import { ALL_SOURCES, type InstalledPackage, type Source } from "../lib/types";

/** Passt der Name (oder die ID) der App zum Suchbegriff – oder nur ein Stichwort? */
export function matchesName(app: AppGroup, query: string): boolean {
  const q = normalize(query);
  if (!q) return true;
  return app.options.some(
    (o) =>
      normalize(o.name).includes(q) ||
      normalize(o.id).includes(q) ||
      Boolean(o.matched?.toLowerCase().startsWith("moniker")),
  );
}

export function applyFilter(
  apps: AppGroup[],
  query: string,
  filter: SearchFilter,
  installed: InstalledPackage[] | null,
): { shown: AppGroup[]; hiddenWeak: number } {
  let list = apps;
  if (filter.source !== "all") {
    const src = filter.source;
    list = list
      .filter((a) => a.options.some((o) => o.source === src))
      // Gefilterte Quelle auf der Karte vorauswählen.
      .map((a) => ({ ...a, options: [...a.options].sort((x, y) => Number(y.source === src) - Number(x.source === src)) }));
  }
  if (filter.hideInstalled) list = list.filter((a) => !a.options.some((o) => isInstalled(installed, o.id, o.source, a.name)));
  let hiddenWeak = 0;
  if (filter.matchingOnly) {
    const strong = list.filter((a) => matchesName(a, query));
    hiddenWeak = list.length - strong.length;
    list = strong;
  }
  list = filter.sort === "name" ? [...list].sort((a, b) => a.name.localeCompare(b.name)) : rankApps(list, query);
  return { shown: list, hiddenWeak };
}

const FIRST_PAGE = 12;
const PAGE = 24;

export function SearchView() {
  const t = useStore((s) => s.t);
  const query = useStore((s) => s.query);
  const results = useStore((s) => s.results);
  const errors = useStore((s) => s.searchErrors);
  const searching = useStore((s) => s.searching);
  const pending = useStore((s) => s.pendingSources);
  const filter = useStore((s) => s.searchFilter);
  const setFilter = useStore((s) => s.setSearchFilter);
  const installed = useStore((s) => s.installed);

  // Gleiche App aus mehreren Quellen = eine Karte mit Quellenauswahl.
  const apps = useMemo(() => groupPackages(results), [results]);
  const { shown, hiddenWeak } = useMemo(() => applyFilter(apps, query, filter, installed), [apps, query, filter, installed]);
  const counts = useMemo(() => {
    const c: Partial<Record<Source, number>> = {};
    for (const a of apps) for (const o of a.options) c[o.source] = (c[o.source] ?? 0) + 1;
    return c;
  }, [apps]);

  // Erst die besten Treffer, der Rest auf Wunsch.
  const [limit, setLimit] = useState(FIRST_PAGE);
  useEffect(() => setLimit(FIRST_PAGE), [query, filter]);
  const visible = shown.slice(0, limit);

  const waiting = searching && results.length === 0;
  const q = query.trim();
  const filtered = filter.source !== "all" || filter.hideInstalled || filter.matchingOnly;

  return (
    <div className="view">
      <div className="view__header">
        <h1>{waiting ? t("search.searching") : shown.length === 1
            ? t("search.resultOne", { query: q })
            : t("search.results", { count: shown.length, query: q })}</h1>
      </div>

      {pending.length > 0 && !waiting && (
        <div className="search-pending">
          <span className="spinner spinner--sm" aria-hidden />
          {t("search.pending", { sources: pending.map((s) => t(`source.${s}`)).join(", ") })}
        </div>
      )}

      {apps.length > 0 && (
        <div className="filterbar">
          <div className="chips" role="radiogroup" aria-label={t("search.filter.source")}>
            <button role="radio" aria-checked={filter.source === "all"} className={`chip ${filter.source === "all" ? "is-active" : ""}`}
              onClick={() => setFilter({ source: "all" })}>
              {t("search.allSources")} <span>{apps.length}</span>
            </button>
            {ALL_SOURCES.filter((s) => counts[s]).map((s) => (
              <button key={s} role="radio" aria-checked={filter.source === s} className={`chip ${filter.source === s ? "is-active" : ""}`}
                onClick={() => setFilter({ source: s })}>
                {t(`source.${s}`)} <span>{counts[s]}</span>
              </button>
            ))}
          </div>
          <div className="filterbar__toggles">
            <label className="checkbox small">
              <input type="checkbox" checked={filter.matchingOnly} onChange={(e) => setFilter({ matchingOnly: e.target.checked })} />
              {t("search.filter.matching")}
            </label>
            <label className="checkbox small">
              <input type="checkbox" checked={filter.hideInstalled} onChange={(e) => setFilter({ hideInstalled: e.target.checked })} />
              {t("search.filter.hideInstalled")}
            </label>
            <select aria-label={t("search.sort.relevance")} value={filter.sort}
              onChange={(e) => setFilter({ sort: e.target.value as SearchFilter["sort"] })}>
              <option value="relevance">{t("search.sort.relevance")}</option>
              <option value="name">{t("search.sort.name")}</option>
            </select>
          </div>
        </div>
      )}

      {errors.map((e) => (
        <div key={e.source} className="notice notice--warn">
          <AlertTriangle size={16} />
          {t("search.sourceError", { source: t(`source.${e.source}`), message: e.message })}
        </div>
      ))}

      {waiting ? (
        <div className="grid">
          {Array.from({ length: 8 }, (_, i) => (
            <div key={i} className="card card--skeleton" aria-hidden />
          ))}
        </div>
      ) : apps.length === 0 ? (
        <EmptyState icon={<SearchX size={36} />} title={t("search.empty", { query: q })} hint={t("search.emptyHint")} />
      ) : shown.length === 0 && filtered ? (
        <EmptyState icon={<SearchX size={36} />} title={t("search.noneFiltered")} />
      ) : (
        <div className="grid">
          {visible.map((a) => (
            <PackageCard key={`${a.key}|${a.options[0].source}`} app={a} showTrust />
          ))}
        </div>
      )}
      {shown.length > visible.length && (
        <div className="more-row">
          <button className="btn btn--secondary" onClick={() => setLimit((l) => l + PAGE)}>
            {t("search.showMore", { count: shown.length - visible.length })}
          </button>
        </div>
      )}

      {hiddenWeak > 0 && !waiting && (
        <div className="hidden-hint">
          {t("search.hiddenWeak", { count: hiddenWeak })}
          <button className="btn btn--ghost btn--sm" onClick={() => setFilter({ matchingOnly: false })}>{t("search.showAll")}</button>
        </div>
      )}
      {waiting && <Spinner />}
    </div>
  );
}
