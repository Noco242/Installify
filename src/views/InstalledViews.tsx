import { ArrowUpCircle, ExternalLink, PackageOpen, PartyPopper, RefreshCw, Trash2 } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { AppIcon, EmptyState, ProgressBar, SourceBadge, Spinner } from "../components/common";
import { getBackend } from "../lib/api";
import { jobFor, useStore } from "../lib/store";
import { packageKey, type InstalledPackage } from "../lib/types";

function Row({ pkg, mode }: { pkg: InstalledPackage; mode: "installed" | "updates" }) {
  const t = useStore((s) => s.t);
  const jobs = useStore((s) => s.jobs);
  const enqueue = useStore((s) => s.enqueue);
  const toast = useStore((s) => s.toast);
  const openDetails = useStore((s) => s.openDetails);
  const job = jobFor(jobs, pkg.source, pkg.id);
  const busy = job && (job.status === "queued" || job.status === "running");

  const run = (action: "upgrade" | "uninstall") =>
    enqueue([{ packageId: pkg.id, name: pkg.name, source: pkg.source, action }]);

  const open = async () => {
    const b = await getBackend();
    const target = await b.findLaunchTarget(pkg.name, pkg.id);
    if (target) await b.launchApp(target);
    else toast(t("error.noLaunch"), "error");
  };

  return (
    <div className="list-row">
      <AppIcon id={pkg.id} name={pkg.name} size={40} source={pkg.source} />
      <button className="list-row__main" onClick={() =>
          pkg.source &&
          openDetails({ name: pkg.name, options: [{ id: pkg.id, name: pkg.name, version: pkg.version, source: pkg.source, matched: null }] })
        }
        disabled={!pkg.source}>
        <strong title={pkg.name}>{pkg.name}</strong>
        <span className="muted small" title={pkg.id}>{pkg.id}</span>
      </button>
      <div className="list-row__version">
        {pkg.version && <span className="muted small">{pkg.version}</span>}
        {pkg.available && (
          <span className="version-new">
            <ArrowUpCircle size={13} /> {pkg.available}
          </span>
        )}
      </div>
      <SourceBadge source={pkg.source} />
      <div className="list-row__actions">
        {busy ? (
          <div className="list-row__progress">
            <ProgressBar value={job!.status === "queued" ? 0 : job!.progress} />
            <span className="muted small">
              {job!.status === "queued" ? t("status.inQueue") : t(job!.action === "uninstall" ? "status.uninstalling" : "status.upgrading")}
            </span>
          </div>
        ) : (
          <>
            {pkg.available && (
              <button className="btn btn--primary btn--sm" onClick={() => void run("upgrade")}>
                <RefreshCw size={14} /> {t("action.upgrade")}
              </button>
            )}
            {mode === "installed" && (
              <>
                <button className="btn btn--icon btn--ghost" title={t("action.open")} aria-label={t("action.open")} onClick={() => void open()}>
                  <ExternalLink size={16} />
                </button>
                <button className="btn btn--icon btn--ghost btn--danger-ghost" title={t("action.uninstall")} aria-label={t("action.uninstall")}
                  onClick={() => void run("uninstall")}>
                  <Trash2 size={16} />
                </button>
              </>
            )}
          </>
        )}
      </div>
    </div>
  );
}

export function InstalledView() {
  const t = useStore((s) => s.t);
  const installed = useStore((s) => s.installed);
  const loading = useStore((s) => s.loadingInstalled);
  const load = useStore((s) => s.loadInstalled);
  const [filter, setFilter] = useState("");

  useEffect(() => void load(), [load]);

  const shown = useMemo(() => {
    const q = filter.trim().toLowerCase();
    const list = installed ?? [];
    return q ? list.filter((p) => p.name.toLowerCase().includes(q) || p.id.toLowerCase().includes(q)) : list;
  }, [installed, filter]);

  return (
    <div className="view">
      <div className="view__header">
        <div>
          <h1>{t("installed.title")}</h1>
          {installed && <p className="muted">{t("installed.count", { count: installed.length })}</p>}
        </div>
        <div className="row gap-s">
          <input className="input" placeholder={t("installed.filter")} value={filter} onChange={(e) => setFilter(e.target.value)} />
          <button className="btn btn--secondary" onClick={() => void load(true)} disabled={loading}>
            <RefreshCw size={15} className={loading ? "spin" : ""} /> {t("action.refresh")}
          </button>
        </div>
      </div>
      {loading && !installed ? (
        <Spinner label={t("installed.loading")} />
      ) : shown.length === 0 ? (
        <EmptyState icon={<PackageOpen size={36} />} title={t("installed.empty")} />
      ) : (
        <div className="list">
          {shown.map((p) => (
            <Row key={packageKey(p)} pkg={p} mode="installed" />
          ))}
        </div>
      )}
    </div>
  );
}

export function UpdatesView() {
  const t = useStore((s) => s.t);
  const upgrades = useStore((s) => s.upgrades);
  const loading = useStore((s) => s.loadingUpgrades || s.checkingUpgrades);
  const load = useStore((s) => s.loadUpgrades);
  const enqueue = useStore((s) => s.enqueue);

  useEffect(() => void load(), [load]);

  const list = upgrades ?? [];
  const upgradeAll = () =>
    enqueue(list.map((p) => ({ packageId: p.id, name: p.name, source: p.source, action: "upgrade" as const })));

  return (
    <div className="view">
      <div className="view__header">
        <div>
          <h1>{t("updates.title")}</h1>
          {upgrades && list.length > 0 && <p className="muted">{t("updates.count", { count: list.length })}</p>}
        </div>
        <div className="row gap-s">
          <button className="btn btn--secondary" onClick={() => void load(true)} disabled={loading}>
            <RefreshCw size={15} className={loading ? "spin" : ""} /> {t("action.refresh")}
          </button>
          {list.length > 0 && (
            <button className="btn btn--primary" onClick={() => void upgradeAll()}>
              <ArrowUpCircle size={15} /> {t("action.upgradeAll", { count: list.length })}
            </button>
          )}
        </div>
      </div>
      {loading && !upgrades ? (
        <Spinner label={t("updates.checking")} />
      ) : list.length === 0 ? (
        <EmptyState icon={<PartyPopper size={36} />} title={t("updates.none")} />
      ) : (
        <div className="list">
          {list.map((p) => (
            <Row key={packageKey(p)} pkg={p} mode="updates" />
          ))}
        </div>
      )}
    </div>
  );
}
