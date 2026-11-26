import {
  CheckCircle2,
  Compass,
  Download,
  LayoutGrid,
  RefreshCw,
  Search,
  Settings as SettingsIcon,
  ShieldCheck,
  ShieldOff,
  X,
  XCircle,
  Info,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useStore, type View } from "../lib/store";

export function Sidebar() {
  const view = useStore((s) => s.view);
  const setView = useStore((s) => s.setView);
  const t = useStore((s) => s.t);
  const env = useStore((s) => s.env);
  const upgrades = useStore((s) => s.upgrades);
  const active = useStore((s) => s.jobs.filter((j) => j.status === "queued" || j.status === "running").length);
  const setAdminPrompt = useStore((s) => s.setAdminPrompt);

  const items: { id: View; label: string; icon: React.ReactNode; badge?: number }[] = [
    { id: "discover", label: t("nav.discover"), icon: <Compass size={19} /> },
    { id: "installed", label: t("nav.installed"), icon: <LayoutGrid size={19} /> },
    { id: "updates", label: t("nav.updates"), icon: <RefreshCw size={19} />, badge: upgrades?.length || undefined },
    { id: "downloads", label: t("nav.downloads"), icon: <Download size={19} />, badge: active || undefined },
  ];

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand__logo" aria-hidden>
          <Download size={18} strokeWidth={2.6} />
        </div>
        <span>Installify</span>
      </div>
      <nav className="nav">
        {items.map((it) => (
          <button key={it.id} className={`nav__item ${view === it.id || (it.id === "discover" && view === "search") ? "is-active" : ""}`}
            onClick={() => setView(it.id)}>
            {it.icon}
            <span>{it.label}</span>
            {it.badge ? <span className="nav__badge">{it.badge}</span> : null}
          </button>
        ))}
      </nav>
      <div className="sidebar__bottom">
        <button className={`nav__item ${view === "settings" ? "is-active" : ""}`} onClick={() => setView("settings")}>
          <SettingsIcon size={19} />
          <span>{t("nav.settings")}</span>
        </button>
        {env && env.platform === "windows" && (
          <button className={`admin-chip ${env.elevated ? "is-on" : ""}`}
            onClick={() => !env.elevated && setAdminPrompt(true)} disabled={env.elevated}>
            {env.elevated ? <ShieldCheck size={15} /> : <ShieldOff size={15} />}
            {env.elevated ? t("admin.badge") : t("admin.badgeOff")}
          </button>
        )}
      </div>
    </aside>
  );
}

export function SearchBar() {
  const t = useStore((s) => s.t);
  const search = useStore((s) => s.search);
  const storeQuery = useStore((s) => s.query);
  const [value, setValue] = useState(storeQuery);
  const ref = useRef<HTMLInputElement>(null);

  useEffect(() => setValue(storeQuery), [storeQuery]);

  // Strg+K oder / fokussiert die Suche.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const typing = (e.target as HTMLElement)?.tagName === "INPUT";
      if ((e.key === "k" && (e.ctrlKey || e.metaKey)) || (e.key === "/" && !typing)) {
        e.preventDefault();
        ref.current?.focus();
        ref.current?.select();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  return (
    <form className="searchbar" role="search" onSubmit={(e) => { e.preventDefault(); void search(value); }}>
      <Search size={18} className="searchbar__icon" />
      <input ref={ref} value={value} onChange={(e) => setValue(e.target.value)} placeholder={t("search.placeholder")}
        aria-label={t("search.placeholder")} maxLength={100} spellCheck={false} />
      {value && (
        <button type="button" className="searchbar__clear" aria-label={t("action.close")}
          onClick={() => { setValue(""); void search(""); }}>
          <X size={16} />
        </button>
      )}
      <kbd>Ctrl K</kbd>
    </form>
  );
}

export function Toasts() {
  const toasts = useStore((s) => s.toasts);
  const dismiss = useStore((s) => s.dismissToast);
  return (
    <div className="toasts" aria-live="polite">
      {toasts.map((t) => (
        <div key={t.id} className={`toast toast--${t.kind}`}>
          {t.kind === "success" ? <CheckCircle2 size={18} /> : t.kind === "error" ? <XCircle size={18} /> : <Info size={18} />}
          <span>{t.text}</span>
          {t.action && (
            <button className="btn btn--sm btn--secondary" onClick={() => { t.action!.run(); dismiss(t.id); }}>
              {t.action.label}
            </button>
          )}
          <button className="toast__close" aria-label="×" onClick={() => dismiss(t.id)}><X size={14} /></button>
        </div>
      ))}
    </div>
  );
}

export function SelectionBar() {
  const selection = useStore((s) => s.selection);
  const installSelection = useStore((s) => s.installSelection);
  const clearSelection = useStore((s) => s.clearSelection);
  const t = useStore((s) => s.t);
  const count = Object.keys(selection).length;
  if (count === 0) return null;
  return (
    <div className="selection-bar" role="region" aria-label="selection">
      <span><strong>{count}</strong> ✓</span>
      <button className="btn btn--ghost btn--sm" onClick={clearSelection}>{t("action.clearSelection")}</button>
      <button className="btn btn--primary" onClick={() => void installSelection()}>
        <Download size={15} /> {t("action.installSelected", { count })}
      </button>
    </div>
  );
}

export function AdminPrompt() {
  const open = useStore((s) => s.adminPromptOpen);
  const setOpen = useStore((s) => s.setAdminPrompt);
  const relaunch = useStore((s) => s.relaunchElevated);
  const updateSettings = useStore((s) => s.updateSettings);
  const t = useStore((s) => s.t);
  const [remember, setRemember] = useState(false);
  if (!open) return null;

  const choose = async (elevate: boolean) => {
    if (remember) await updateSettings({ elevation: elevate ? "always" : "never" });
    setOpen(false);
    if (elevate) await relaunch();
  };

  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-labelledby="admin-title">
      <div className="modal">
        <div className="modal__icon"><ShieldCheck size={28} /></div>
        <h2 id="admin-title">{t("admin.title")}</h2>
        <p>{t("admin.body")}</p>
        <p className="muted small">{t("admin.note")}</p>
        <label className="checkbox">
          <input type="checkbox" checked={remember} onChange={(e) => setRemember(e.target.checked)} />
          {t("admin.remember")}
        </label>
        <div className="modal__actions">
          <button className="btn btn--ghost" onClick={() => void choose(false)}>{t("admin.continue")}</button>
          <button className="btn btn--primary" onClick={() => void choose(true)}>
            <ShieldCheck size={16} /> {t("admin.relaunch")}
          </button>
        </div>
      </div>
    </div>
  );
}
