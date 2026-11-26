import { AlertTriangle, SearchX } from "lucide-react";
import { useMemo } from "react";
import { EmptyState, Spinner } from "../components/common";
import { PackageCard } from "../components/PackageCard";
import { useStore } from "../lib/store";
import { groupPackages } from "../lib/group";

export function SearchView() {
  const t = useStore((s) => s.t);
  const query = useStore((s) => s.query);
  const results = useStore((s) => s.results);
  const errors = useStore((s) => s.searchErrors);
  const searching = useStore((s) => s.searching);
  // Gleiche App aus mehreren Quellen = eine Karte mit Quellenauswahl.
  const apps = useMemo(() => groupPackages(results), [results]);

  return (
    <div className="view">
      <div className="view__header">
        <h1>{searching ? t("search.searching") : apps.length === 1
            ? t("search.resultOne", { query: query.trim() })
            : t("search.results", { count: apps.length, query: query.trim() })}</h1>
      </div>

      {errors.map((e) => (
        <div key={e.source} className="notice notice--warn">
          <AlertTriangle size={16} />
          {t("search.sourceError", { source: t(`source.${e.source}`), message: e.message })}
        </div>
      ))}

      {searching ? (
        <div className="grid">
          {Array.from({ length: 8 }, (_, i) => (
            <div key={i} className="card card--skeleton" aria-hidden />
          ))}
        </div>
      ) : results.length === 0 ? (
        <EmptyState icon={<SearchX size={36} />} title={t("search.empty", { query: query.trim() })} hint={t("search.emptyHint")} />
      ) : (
        <div className="grid">
          {apps.map((a) => (
            <PackageCard key={a.key} app={a} />
          ))}
        </div>
      )}
      {searching && <Spinner />}
    </div>
  );
}
