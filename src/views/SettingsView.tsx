import { CheckCircle2, ShieldCheck } from "lucide-react";
import { getBackend } from "../lib/api";
import { useStore } from "../lib/store";
import { ALL_SOURCES, type ElevationMode, type Language, type Source, type Theme } from "../lib/types";

function Segmented<T extends string>({ value, options, onChange, label }: {
  value: T;
  options: { value: T; label: string }[];
  onChange: (v: T) => void;
  label: string;
}) {
  return (
    <div className="segmented" role="radiogroup" aria-label={label}>
      {options.map((o) => (
        <button key={o.value} role="radio" aria-checked={value === o.value} className={value === o.value ? "is-active" : ""}
          onClick={() => onChange(o.value)}>
          {o.label}
        </button>
      ))}
    </div>
  );
}

export function SettingsView() {
  const t = useStore((s) => s.t);
  const settings = useStore((s) => s.settings);
  const update = useStore((s) => s.updateSettings);
  const env = useStore((s) => s.env);
  const enqueue = useStore((s) => s.enqueue);
  const relaunch = useStore((s) => s.relaunchElevated);

  const provider = (s: Source) => env?.providers.find((p) => p.source === s);
  const toggleSource = (s: Source) => {
    const has = settings.sources.includes(s);
    const sources = has ? settings.sources.filter((x) => x !== s) : [...settings.sources, s];
    if (sources.length > 0) void update({ sources });
  };

  const setup = (s: Source) => {
    if (s === "chocolatey")
      void enqueue([{ packageId: "Chocolatey.Chocolatey", name: "Chocolatey", source: "winget", action: "install" }]);
    if (s === "scoop") void enqueue([{ packageId: "scoop", name: "Scoop", source: "scoop", action: "install" }]);
  };

  const setupScoopBuckets = () =>
    void enqueue([{ packageId: "scoop-buckets", name: "Scoop: extras", source: "scoop", action: "install" }]);

  return (
    <div className="view view--narrow">
      <div className="view__header">
        <h1>{t("settings.title")}</h1>
      </div>

      <section className="panel">
        <h3>{t("settings.language")}</h3>
        <Segmented<Language | "system">
          label={t("settings.language")}
          value={settings.language ?? "system"}
          onChange={(v) => void update({ language: v === "system" ? null : v })}
          options={[
            { value: "system", label: t("settings.language.system") },
            { value: "de", label: "Deutsch" },
            { value: "en", label: "English" },
          ]}
        />
        <h3>{t("settings.theme")}</h3>
        <Segmented<Theme>
          label={t("settings.theme")}
          value={settings.theme}
          onChange={(theme) => void update({ theme })}
          options={[
            { value: "system", label: t("settings.theme.system") },
            { value: "light", label: t("settings.theme.light") },
            { value: "dark", label: t("settings.theme.dark") },
          ]}
        />
      </section>

      <section className="panel">
        <h3>{t("settings.sources")}</h3>
        <p className="muted small">{t("settings.sourcesHint")}</p>
        <div className="source-list">
          {ALL_SOURCES.map((s) => {
            const p = provider(s);
            const available = p?.available ?? false;
            return (
              <div key={s} className="source-row">
                <label className="checkbox">
                  <input type="checkbox" checked={settings.sources.includes(s)} disabled={!available}
                    onChange={() => toggleSource(s)} />
                  <span className={`badge badge--${s}`}>{t(`source.${s}`)}</span>
                  {p?.needsAdmin && <span className="muted tiny">({t("settings.needsAdmin")})</span>}
                </label>
                {available && s === "scoop" && (p?.missingBuckets?.length ?? 0) > 0 ? (
                  <div className="row gap-s">
                    <span className="muted small">{t("settings.scoopBuckets")}</span>
                    <button className="btn btn--secondary btn--sm" onClick={() => setupScoopBuckets()}>{t("settings.setup")}</button>
                  </div>
                ) : available ? (
                  <CheckCircle2 size={16} className="c-success" />
                ) : (
                  <div className="row gap-s">
                    <span className="muted small">{t("settings.notInstalled")}</span>
                    {(s === "chocolatey" || s === "scoop") && (
                      <button className="btn btn--secondary btn--sm" onClick={() => setup(s)}>{t("settings.setup")}</button>
                    )}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </section>

      <section className="panel">
        <h3>{t("settings.behavior")}</h3>
        <label className="checkbox">
          <input type="checkbox" checked={settings.autoLaunch} onChange={(e) => void update({ autoLaunch: e.target.checked })} />
          {t("settings.autoLaunch")}
        </label>
        <label className="checkbox">
          <input type="checkbox" checked={settings.backgroundMode} onChange={(e) => void update({ backgroundMode: e.target.checked })} />
          {t("settings.backgroundMode")}
        </label>
        <p className="muted small setting-hint">{t("settings.backgroundModeHint")}</p>
        <label className="checkbox">
          <input type="checkbox" checked={settings.updateCheck} onChange={(e) => void update({ updateCheck: e.target.checked })} />
          {t("settings.updateCheck")}
        </label>
        <label className="checkbox">
          <input type="checkbox" checked={settings.notifications} onChange={(e) => void update({ notifications: e.target.checked })} />
          {t("settings.notifications")}
        </label>
      </section>

      <section className="panel">
        <h3>{t("settings.elevation")}</h3>
        <p className="muted small">{t("settings.elevationHint")}</p>
        <Segmented<ElevationMode>
          label={t("settings.elevation")}
          value={settings.elevation}
          onChange={(elevation) => void update({ elevation })}
          options={[
            { value: "ask", label: t("settings.elevation.ask") },
            { value: "always", label: t("settings.elevation.always") },
            { value: "never", label: t("settings.elevation.never") },
          ]}
        />
        {env && !env.elevated && (
          <button className="btn btn--secondary" onClick={() => void relaunch()}>
            <ShieldCheck size={15} /> {t("admin.relaunch")}
          </button>
        )}
      </section>

      <section className="panel">
        <h3>{t("settings.about")}</h3>
        <p className="muted small">
          {t("settings.version", { version: env?.version ?? "–" })} · {env?.platform} {env?.arch}
        </p>
        <button className="link small" onClick={() => void getBackend().then((b) => b.openUrl("https://learn.microsoft.com/windows/package-manager/"))}>
          winget
        </button>
      </section>
    </div>
  );
}
