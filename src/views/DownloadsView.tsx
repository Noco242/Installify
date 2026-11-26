import { Ban, CheckCircle2, Clock, Download, ExternalLink, FileText, Globe, RefreshCw, RotateCcw, Trash2, X, XCircle } from "lucide-react";
import { AppIcon, EmptyState, ProgressBar, SourceBadge } from "../components/common";
import { getBackend } from "../lib/api";
import { parseError, translateError, type TranslationKey } from "../lib/i18n";
import { useStore } from "../lib/store";
import type { Job } from "../lib/types";

function StatusIcon({ job }: { job: Job }) {
  switch (job.status) {
    case "succeeded":
      return <CheckCircle2 size={18} className="c-success" />;
    case "failed":
      return <XCircle size={18} className="c-danger" />;
    case "cancelled":
      return <Ban size={18} className="muted" />;
    case "queued":
      return <Clock size={18} className="muted" />;
    default:
      return <Download size={18} className="c-accent" />;
  }
}

function JobRow({ job }: { job: Job }) {
  const t = useStore((s) => s.t);
  const language = useStore((s) => s.language);
  const b = () => getBackend();
  const active = job.status === "queued" || job.status === "running";
  const actionLabel = t(`action.${job.action}`);
  const enqueue = useStore((s) => s.enqueue);
  const toast = useStore((s) => s.toast);
  const error = parseError(job.error);
  const hintKey =
    error.code === "installer_failed" || error.code === "technology_mismatch"
      ? (`jobs.hint.${error.code}` as TranslationKey)
      : null;
  const reinstall = () =>
    void enqueue([
      { packageId: job.packageId, name: job.name, source: job.source, action: "uninstall" },
      { packageId: job.packageId, name: job.name, source: job.source, action: "install" },
    ]);
  const website = async () => {
    const backend = await b();
    const d = job.source ? await backend.packageDetails(job.packageId, job.source).catch(() => null) : null;
    if (d?.homepage) await backend.openUrl(d.homepage);
    else toast(t("details.noDescription"), "error");
  };

  return (
    <div className={`list-row job job--${job.status}`}>
      <AppIcon id={job.packageId} name={job.name} size={40} source={job.source} />
      <div className="list-row__main is-static">
        <strong>{job.name}</strong>
        <span className="muted small">
          {actionLabel} · {t(`status.${job.status}`)}
          {job.status === "running" && job.progress !== null && ` · ${Math.round(job.progress * 100)} %`}
        </span>
        {job.status === "running" && <ProgressBar value={job.progress} />}
        {job.status === "running" && job.message && <span className="muted tiny ellipsis">{job.message}</span>}
        {job.status === "failed" && <span className="c-danger small">{translateError(language, job.error)}</span>}
        {job.status === "failed" && hintKey && <span className="muted small">{t(hintKey)}</span>}
      </div>
      <StatusIcon job={job} />
      <SourceBadge source={job.source} />
      <div className="list-row__actions">
        {active && (
          <button className="btn btn--ghost btn--sm" onClick={() => void b().then((x) => x.cancelJob(job.id))}>
            <X size={14} /> {t("action.cancel")}
          </button>
        )}
        {job.status === "failed" && error.code === "technology_mismatch" && (
          <button className="btn btn--primary btn--sm" onClick={reinstall}>
            <RefreshCw size={14} /> {t("jobs.reinstall")}
          </button>
        )}
        {job.status === "failed" && error.code === "installer_failed" && job.source && (
          <button className="btn btn--ghost btn--sm" onClick={() => void website()}>
            <Globe size={14} /> {t("action.website")}
          </button>
        )}
        {job.status === "failed" && error.log && (
          <button className="btn btn--ghost btn--sm" onClick={() => void b().then((x) => x.openLog(error.log!))}>
            <FileText size={14} /> {t("jobs.openLog")}
          </button>
        )}
        {(job.status === "failed" || job.status === "cancelled") && (
          <button className="btn btn--secondary btn--sm" onClick={() => void b().then((x) => x.retryJob(job.id))}>
            <RotateCcw size={14} /> {t("action.retry")}
          </button>
        )}
        {job.status === "succeeded" && job.launchTarget && (
          <button className="btn btn--primary btn--sm" onClick={() => void b().then((x) => x.launchApp(job.launchTarget!))}>
            <ExternalLink size={14} /> {t("action.open")}
          </button>
        )}
      </div>
    </div>
  );
}

export function DownloadsView() {
  const t = useStore((s) => s.t);
  const jobs = useStore((s) => s.jobs);
  const finished = jobs.some((j) => j.status !== "queued" && j.status !== "running");
  const ordered = [...jobs].sort((a, b) => rank(a) - rank(b) || b.id - a.id);

  return (
    <div className="view">
      <div className="view__header">
        <h1>{t("jobs.title")}</h1>
        {finished && (
          <button className="btn btn--secondary" onClick={() => void getBackend().then((b) => b.clearFinished())}>
            <Trash2 size={15} /> {t("action.clearFinished")}
          </button>
        )}
      </div>
      {jobs.length === 0 ? (
        <EmptyState icon={<Download size={36} />} title={t("jobs.empty")} />
      ) : (
        <div className="list">
          {ordered.map((j) => (
            <JobRow key={j.id} job={j} />
          ))}
        </div>
      )}
    </div>
  );
}

const rank = (j: Job) => (j.status === "running" ? 0 : j.status === "queued" ? 1 : 2);
