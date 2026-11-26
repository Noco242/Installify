import { Box, Briefcase, Code, Gamepad2, Globe, MessageCircle, Music, Palette, Shield, Wrench, type LucideIcon } from "lucide-react";
import { useMemo } from "react";
import { PackageCard } from "../components/PackageCard";
import { CATEGORIES, FEATURED, catalogApp, type CatalogApp } from "../lib/catalog";
import { useAlternatives } from "../lib/alternatives";
import { useStore } from "../lib/store";
import type { AppGroup } from "../lib/group";

const CATEGORY_ICONS: Record<string, LucideIcon> = { Globe, MessageCircle, Music, Palette, Code, Gamepad2, Briefcase, Wrench, Shield };

const toApp = (a: CatalogApp): AppGroup => ({
  key: `winget:${a.id}`,
  name: a.name,
  options: [{ id: a.id, name: a.name, version: null, source: "winget", matched: null }],
});

/** Katalog-Karte; ergänzt im Hintergrund Scoop/Chocolatey als weitere Quellen. */
function CatalogCard({ app, subtitle }: { app: CatalogApp; subtitle: string }) {
  const group = useAlternatives(useMemo(() => toApp(app), [app]));
  return <PackageCard app={group} subtitle={subtitle} />;
}

export function DiscoverView() {
  const t = useStore((s) => s.t);
  const language = useStore((s) => s.language);
  const featured = useMemo(() => FEATURED.map(catalogApp).filter(Boolean) as CatalogApp[], []);
  const describe = (a: CatalogApp) => (language === "de" ? a.de : a.en);

  return (
    <div className="view">
      <section className="hero">
        <h1>{t("home.title")}</h1>
        <p>{t("home.subtitle")}</p>
      </section>

      <section className="section">
        <h2 className="section__title">{t("home.featured")}</h2>
        <div className="grid">
          {featured.map((a) => (
            <CatalogCard key={a.id} app={a} subtitle={describe(a)} />
          ))}
        </div>
      </section>

      {CATEGORIES.map((cat) => {
        const Icon = CATEGORY_ICONS[cat.icon] ?? Box;
        return (
          <section className="section" key={cat.key} id={cat.key}>
            <h2 className="section__title">
              <Icon size={18} /> {t(cat.key)}
            </h2>
            <div className="grid">
              {cat.apps.map((a) => (
                <CatalogCard key={a.id} app={a} subtitle={describe(a)} />
              ))}
            </div>
          </section>
        );
      })}
    </div>
  );
}
