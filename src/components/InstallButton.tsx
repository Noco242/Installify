import { Check, Download, ExternalLink, Loader2, RotateCcw, X } from "lucide-react";
import { getBackend } from "../lib/api";
import { isInstalled } from "../lib/group";
import { jobFor, useStore } from "../lib/store";
import type { Package, Source } from "../lib/types";

interface Props {
  id: string;
  name: string;
  source: Source;
  /** Kompakte Darstellung für Listen. */
  compact?: boolean;
  /** Andere Quellen derselben App – werden angeboten, falls die Installation scheitert. */
  alternatives?: Package[];
}

/** Installieren-Knopf, der den Zustand in der Warteschlange kennt. */
export function InstallButton({ id, name, source, compact, alternatives }: Props) {
  const t = useStore((s) => s.t);
  const jobs = useStore((s) => s.jobs);
  const installed = useStore((s) => s.installed);
  const install = useStore((s) => s.install);
  const toast = useStore((s) => s.toast);

  const job = jobFor(jobs, source, id);
  const installedNow = isInstalled(installed, id, source, name);

  const stop = (e: React.MouseEvent) => e.stopPropagation();

  const open = async (target: string | null) => {
    const b = await getBackend();
    const appId = target ?? (await b.findLaunchTarget(name, id));
    if (appId) await b.launchApp(appId);
    else toast(t("error.noLaunch"), "error");
  };

  if (job && (job.status === "queued" || job.status === "running")) {
    const pct = job.progress === null ? null : Math.round(job.progress * 100);
    return (
      <div className="install-btn-group" onClick={stop}>
        <button className={`btn btn--progress ${compact ? "btn--sm" : ""}`} disabled
          style={{ "--pct": `${pct ?? 0}%` } as React.CSSProperties}>
          <Loader2 size={15} className="spin" />
          {job.status === "queued" ? t("status.inQueue") : pct !== null ? `${pct} %` : t("status.installing")}
        </button>
        <button className="btn btn--icon btn--ghost" title={t("action.cancel")} aria-label={t("action.cancel")}
          onClick={() => void getBackend().then((b) => b.cancelJob(job.id))}>
          <X size={15} />
        </button>
      </div>
    );
  }

  if (job?.status === "failed" && job.action === "install") {
    return (
      <button className={`btn btn--danger ${compact ? "btn--sm" : ""}`}
        onClick={(e) => { stop(e); void getBackend().then((b) => b.retryJob(job.id)); }}>
        <RotateCcw size={15} /> {t("action.retry")}
      </button>
    );
  }

  if ((job?.status === "succeeded" && job.action !== "uninstall") || installedNow) {
    return (
      <button className={`btn btn--secondary ${compact ? "btn--sm" : ""}`}
        onClick={(e) => { stop(e); void open(job?.launchTarget ?? null); }}>
        {job?.launchTarget || installedNow ? <ExternalLink size={15} /> : <Check size={15} />}
        {t("action.open")}
      </button>
    );
  }

  return (
    <button className={`btn btn--primary ${compact ? "btn--sm" : ""}`}
      onClick={(e) => { stop(e); void install({ id, name, source }, alternatives); }}>
      <Download size={15} /> {t("action.install")}
    </button>
  );
}
