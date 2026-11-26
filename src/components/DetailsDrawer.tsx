import { ExternalLink, FileText, X } from "lucide-react";
import { useEffect, useState } from "react";
import { getBackend } from "../lib/api";
import { rememberHomepage } from "../lib/icons";
import { useStore } from "../lib/store";
import type { PackageDetails, Source } from "../lib/types";
import { AppIcon, SourceBadge, Spinner } from "./common";
import { iconHints } from "../lib/group";
import { InstallButton } from "./InstallButton";

export function DetailsDrawer() {
  const target = useStore((s) => s.details);
  const close = useStore((s) => s.openDetails);
  const t = useStore((s) => s.t);
  const [details, setDetails] = useState<PackageDetails | null>(null);
  const [loading, setLoading] = useState(false);
  const [chosenSource, setChosenSource] = useState<Source | null>(null);

  useEffect(() => setChosenSource(target?.chosen ?? target?.options[0]?.source ?? null), [target]);
  const pkg = target?.options.find((o) => o.source === chosenSource) ?? target?.options[0];

  useEffect(() => {
    if (!pkg) return;
    let alive = true;
    setDetails(null);
    setLoading(true);
    void getBackend()
      .then((b) => b.packageDetails(pkg.id, pkg.source))
      .then((d) => {
        if (!alive) return;
        setDetails(d);
        if (d) rememberHomepage(pkg.id, d.homepage);
      })
      .catch(() => alive && setDetails(null))
      .finally(() => alive && setLoading(false));
    return () => {
      alive = false;
    };
  }, [pkg?.id, pkg?.source]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && close(null);
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [close]);

  if (!target || !pkg) return null;
  const open = (url: string) => void getBackend().then((b) => b.openUrl(url));
  const name = target.name || details?.name || pkg.name;

  return (
    <div className="drawer-backdrop" onClick={() => close(null)}>
      <aside className="drawer" onClick={(e) => e.stopPropagation()} role="dialog" aria-label={name}>
        <button className="drawer__close btn btn--icon btn--ghost" onClick={() => close(null)} aria-label={t("action.close")}>
          <X size={18} />
        </button>
        <header className="drawer__head">
          <AppIcon id={target.options[0].id} name={name} size={84} {...iconHints(target.options)} />
          <div>
            <h2>{name}</h2>
            <p className="muted">{details?.publisher ?? pkg.id}</p>
            <div className="row gap-s">
              <SourceBadge source={pkg.source} />
              {(details?.version ?? pkg.version) && <span className="muted small">v{details?.version ?? pkg.version}</span>}
            </div>
          </div>
        </header>
        {target.options.length > 1 && (
          <div className="drawer__section">
            <h4>{t("details.installVia")}</h4>
            <div className="source-options" role="radiogroup" aria-label={t("details.installVia")}>
              {target.options.map((o) => (
                <button key={o.source} role="radio" aria-checked={o.source === pkg.source}
                  className={`source-option ${o.source === pkg.source ? "is-active" : ""}`}
                  onClick={() => setChosenSource(o.source)}>
                  <span className={`badge badge--${o.source}`}>{t(`source.${o.source}`)}</span>
                  <span className="muted small">{o.version ? `v${o.version}` : "–"}</span>
                </button>
              ))}
            </div>
          </div>
        )}
        <div className="drawer__actions">
          <InstallButton id={pkg.id} name={name} source={pkg.source} alternatives={target.options} />
          {details?.homepage && (
            <button className="btn btn--secondary" onClick={() => open(details.homepage!)}>
              <ExternalLink size={15} /> {t("action.website")}
            </button>
          )}
          {details?.releaseNotesUrl && (
            <button className="btn btn--ghost" onClick={() => open(details.releaseNotesUrl!)}>
              <FileText size={15} /> {t("details.releaseNotes")}
            </button>
          )}
        </div>

        {loading ? (
          <Spinner label={t("details.loading")} />
        ) : (
          <>
            <section className="drawer__section">
              <p className="description">{details?.description ?? t("details.noDescription")}</p>
            </section>
            <dl className="facts">
              <dt>{t("details.id")}</dt>
              <dd><code>{pkg.id}</code></dd>
              {details?.publisher && (<><dt>{t("details.publisher")}</dt><dd>{details.publisher}</dd></>)}
              {details?.license && (
                <>
                  <dt>{t("details.license")}</dt>
                  <dd>
                    {details.licenseUrl ? (
                      <button className="link" onClick={() => open(details.licenseUrl!)}>{details.license}</button>
                    ) : (
                      details.license
                    )}
                  </dd>
                </>
              )}
              <dt>{t("details.source")}</dt>
              <dd>{t(`source.${pkg.source}`)}</dd>
            </dl>
            {details && details.tags.length > 0 && (
              <section className="drawer__section">
                <h4>{t("details.tags")}</h4>
                <div className="tags">
                  {details.tags.slice(0, 20).map((tag) => (
                    <span key={tag} className="tag">{tag}</span>
                  ))}
                </div>
              </section>
            )}
          </>
        )}
      </aside>
    </div>
  );
}
