import { CheckCircle2, Clock, Download, ExternalLink, RotateCcw, Trash2, X, XCircle, Ban } from "lucide-react";
import { AppIcon, EmptyState, ProgressBar, SourceBadge } from "../components/common";
import { getBackend } from "../lib/api";
import { translateError } from "../lib/i18n";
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
      </div>
      <StatusIcon job={job} />
      <SourceBadge source={job.source} />
      <div className="list-row__actions">
        {active && (
          <button className="btn btn--ghost btn--sm" onClick={() => void b().then((x) => x.cancelJob(job.id))}>
            <X size={14} /> {t("action.cancel")}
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
