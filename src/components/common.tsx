import { useState } from "react";
import { colorFor, iconUrl, initials } from "../lib/icons";
import { useStore } from "../lib/store";
import type { Source } from "../lib/types";

export function AppIcon({ id, name, size = 48 }: { id: string; name: string; size?: number }) {
  const url = iconUrl(id);
  const [state, setState] = useState<"loading" | "loaded" | "failed">("loading");
  const style = { width: size, height: size, fontSize: size * 0.38, borderRadius: size * 0.26 };
  const showImage = url && state === "loaded";
  return (
    <div className={`app-icon ${showImage ? "app-icon--img" : ""}`} style={{ ...style, background: showImage ? undefined : colorFor(name) }} aria-hidden>
      {!showImage && initials(name)}
      {url && state !== "failed" && (
        <img src={url} alt="" decoding="async" style={showImage ? undefined : { display: "none" }}
          onLoad={(e) => setState(e.currentTarget.naturalWidth > 1 ? "loaded" : "failed")}
          onError={() => setState("failed")} />
      )}
    </div>
  );
}

export function SourceBadge({ source }: { source: Source | null }) {
  const t = useStore((s) => s.t);
  return <span className={`badge badge--${source ?? "local"}`}>{t(`source.${source ?? "local"}`)}</span>;
}

export function ProgressBar({ value }: { value: number | null }) {
  return (
    <div className={`progress ${value === null ? "progress--indeterminate" : ""}`} role="progressbar"
      aria-valuemin={0} aria-valuemax={100} aria-valuenow={value === null ? undefined : Math.round(value * 100)}>
      <div className="progress__bar" style={value === null ? undefined : { width: `${Math.max(3, value * 100)}%` }} />
    </div>
  );
}

export function Spinner({ label }: { label?: string }) {
  return (
    <div className="spinner-row">
      <div className="spinner" aria-hidden />
      {label && <span>{label}</span>}
    </div>
  );
}

export function EmptyState({ icon, title, hint }: { icon: React.ReactNode; title: string; hint?: string }) {
  return (
    <div className="empty">
      <div className="empty__icon">{icon}</div>
      <h3>{title}</h3>
      {hint && <p>{hint}</p>}
    </div>
  );
}
