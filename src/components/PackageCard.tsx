import { Check, ChevronDown } from "lucide-react";
import { useState } from "react";
import type { AppGroup } from "../lib/group";
import { useStore } from "../lib/store";
import type { Package } from "../lib/types";
import { AppIcon, SourceBadge } from "./common";
import { InstallButton } from "./InstallButton";

/** Auswahl, worüber eine App installiert wird. Bei nur einer Quelle ein einfaches Badge. */
export function SourcePicker({ options, value, onChange }: {
  options: Package[];
  value: Package;
  onChange: (p: Package) => void;
}) {
  const t = useStore((s) => s.t);
  if (options.length === 1) return <SourceBadge source={value.source} />;
  return (
    <label className={`source-select badge--${value.source}`} onClick={(e) => e.stopPropagation()}
      title={t("details.installVia")}>
      <select aria-label={t("details.installVia")} value={value.source}
        onChange={(e) => onChange(options.find((o) => o.source === e.target.value) ?? options[0])}>
        {options.map((o) => (
          <option key={o.source} value={o.source}>
            {t(`source.${o.source}`)}{o.version ? ` · ${o.version}` : ""}
          </option>
        ))}
      </select>
      <span>{t(`source.${value.source}`)}</span>
      <span className="source-select__count">+{options.length - 1}</span>
      <ChevronDown size={13} />
    </label>
  );
}

interface Props {
  app: AppGroup;
  subtitle?: string;
  selectable?: boolean;
}

export function PackageCard({ app, subtitle, selectable = true }: Props) {
  const [chosen, setChosen] = useState<Package>(app.options[0]);
  const pkg = app.options.find((o) => o.source === chosen.source) ?? app.options[0];
  const selected = useStore((s) => Boolean(s.selection[app.key]));
  const toggleSelect = useStore((s) => s.toggleSelect);
  const setSelected = useStore((s) => s.setSelected);
  const openDetails = useStore((s) => s.openDetails);
  const t = useStore((s) => s.t);

  const choose = (p: Package) => {
    setChosen(p);
    if (selected) setSelected(app.key, p);
  };
  const details = () => openDetails({ name: app.name, options: app.options, chosen: pkg.source });

  return (
    <article className={`card ${selected ? "card--selected" : ""}`} onClick={details} tabIndex={0}
      onKeyDown={(e) => e.key === "Enter" && details()} aria-label={app.name}>
      {selectable && (
        <button className={`card__check ${selected ? "is-on" : ""}`} aria-pressed={selected}
          aria-label={t("action.select")} title={t("action.select")}
          onClick={(e) => {
            e.stopPropagation();
            toggleSelect(app.key, pkg);
          }}>
          <Check size={13} strokeWidth={3} />
        </button>
      )}
      <div className="card__head">
        <AppIcon id={app.options[0].id} name={app.name} size={52} />
        <div className="card__title">
          <h3 title={app.name}>{app.name}</h3>
          <p className="muted" title={subtitle ?? pkg.id}>{subtitle ?? pkg.id}</p>
        </div>
      </div>
      <div className="card__foot">
        <div className="card__meta">
          <SourcePicker options={app.options} value={pkg} onChange={choose} />
          {pkg.version && app.options.length === 1 && <span className="muted small">v{pkg.version}</span>}
        </div>
        <InstallButton id={pkg.id} name={app.name} source={pkg.source} compact />
      </div>
    </article>
  );
}
