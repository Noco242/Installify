import { useEffect, useMemo, useRef, useState } from "react";
import { colorFor, iconCandidates, initials, lookupHomepage, useIconVersion, type IconHints } from "../lib/icons";
import { useStore } from "../lib/store";
import type { Source } from "../lib/types";

interface AppIconProps extends IconHints {
  id: string;
  name: string;
  size?: number;
}

/** Icon einer App: probiert die Kandidaten der Reihe nach, sonst Buchstaben. */
export function AppIcon({ id, name, size = 48, source, icon, homepage }: AppIconProps) {
  const iconVersion = useIconVersion();
  const candidates = useMemo(
    () => iconCandidates(id, { source, icon, homepage }),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [id, source, icon, homepage, iconVersion],
  );
  const [failed, setFailed] = useState<string[]>([]);
  const [loaded, setLoaded] = useState<string | null>(null);
  const url = candidates.find((c) => !failed.includes(c)) ?? null;

  // Website im Hintergrund nachschlagen, sobald das Icon sichtbar ist; das Icon wird dann genauer.
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const el = ref.current;
    if (!el || typeof IntersectionObserver === "undefined") return;
    const io = new IntersectionObserver((entries) => {
      if (entries.some((e) => e.isIntersecting)) {
        lookupHomepage(id, source);
        io.disconnect();
      }
    });
    io.observe(el);
    return () => io.disconnect();
  }, [id, source]);

  const style = { width: size, height: size, fontSize: size * 0.38, borderRadius: size * 0.26 };
  const showImage = url !== null && loaded === url;
  return (
    <div ref={ref} className={`app-icon ${showImage ? "app-icon--img" : ""}`} style={{ ...style, background: showImage ? undefined : colorFor(name) }} aria-hidden>
      {!showImage && initials(name)}
      {url && (
        <img key={url} src={url} alt="" decoding="async" style={showImage ? undefined : { display: "none" }}
          onLoad={(e) => (e.currentTarget.naturalWidth > 1 ? setLoaded(url) : setFailed((f) => [...f, url]))}
          onError={() => setFailed((f) => [...f, url])} />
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
