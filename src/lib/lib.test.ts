import { describe, expect, it } from "vitest";
import { CATEGORIES, FEATURED, catalogApp } from "./catalog";
import { dictionaries, translate, translateError } from "./i18n";
import { colorFor, domainFromUrl, initials } from "./icons";
import { jobFor, rankResults } from "./store";
import type { Job, Package } from "./types";

describe("i18n", () => {
  it("hat für jeden deutschen Schlüssel eine englische Übersetzung", () => {
    const de = Object.keys(dictionaries.de).sort();
    const en = Object.keys(dictionaries.en).sort();
    expect(en).toEqual(de);
    for (const [key, value] of Object.entries(dictionaries.en)) {
      expect(value, key).not.toBe("");
    }
  });

  it("setzt Platzhalter ein", () => {
    expect(translate("de", "search.results", { count: 3, query: "vlc" })).toBe("3 Ergebnisse für „vlc“");
    expect(translate("en", "action.installSelected", { count: 2 })).toBe("Install 2");
  });

  it("lässt unbekannte Platzhalter stehen", () => {
    expect(translate("de", "toast.queued", {})).toBe("{name} wurde zur Warteschlange hinzugefügt.");
  });

  it("übersetzt Fehlercodes aus dem Backend", () => {
    expect(translateError("de", "code:not_found")).toBe("Paket wurde nicht gefunden.");
    expect(translateError("en", "code:admin_required")).toMatch(/admin rights/);
    expect(translateError("de", "Installer meldet 1603 (Exit-Code 0x00000643)")).toContain("1603");
    expect(translateError("de", "code:gibt_es_nicht")).toBe("code:gibt_es_nicht");
    expect(translateError("de", null)).toBe("Unbekannter Fehler");
  });
});

describe("Katalog", () => {
  const all = CATEGORIES.flatMap((c) => c.apps);

  it("hat eindeutige Paket-IDs", () => {
    const ids = all.map((a) => a.id.toLowerCase());
    expect(new Set(ids).size).toBe(ids.length);
  });

  it("jede Kategorie hat Apps mit Beschreibung in beiden Sprachen", () => {
    for (const c of CATEGORIES) {
      expect(c.apps.length, c.key).toBeGreaterThanOrEqual(4);
      for (const a of c.apps) {
        expect(a.de && a.en && a.domain, a.id).toBeTruthy();
        expect(a.domain).not.toMatch(/^https?:/);
      }
    }
  });

  it("alle beliebten Apps stehen im Katalog", () => {
    for (const id of FEATURED) expect(catalogApp(id), id).toBeDefined();
  });

  it("jede Kategorie hat eine Übersetzung", () => {
    for (const c of CATEGORIES) expect(dictionaries.de[c.key]).toBeTruthy();
  });
});

describe("Icons", () => {
  it("liest die Domain aus der Website", () => {
    expect(domainFromUrl("https://www.videolan.org/vlc/")).toBe("videolan.org");
    expect(domainFromUrl("https://github.com/foo/bar")).toBeNull();
    expect(domainFromUrl("kein link")).toBeNull();
    expect(domainFromUrl(null)).toBeNull();
  });

  it("bildet Initialen", () => {
    expect(initials("VLC media player")).toBe("VM");
    expect(initials("git")).toBe("GI");
    expect(initials("7-Zip")).toBe("7Z");
    expect(initials("!!!")).toBe("?");
  });

  it("vergibt stabile Farben", () => {
    expect(colorFor("Firefox")).toBe(colorFor("Firefox"));
    expect(colorFor("Firefox")).not.toBe(colorFor("Chrome"));
  });
});

describe("rankResults", () => {
  const pkg = (id: string, name: string, source: Package["source"] = "winget", matched: string | null = null): Package => ({
    id,
    name,
    version: null,
    source,
    matched,
  });

  it("stellt exakte Treffer nach vorn und bevorzugt winget", () => {
    const r = rankResults(
      [
        pkg("Cimbali.pympress", "pympress", "winget", "Tag: vlc"),
        pkg("vlc", "vlc", "chocolatey"),
        pkg("VideoLAN.VLC", "VLC media player", "winget", "Moniker: vlc"),
        pkg("main/vlc", "vlc", "scoop"),
      ],
      "vlc",
    );
    expect(r.map((p) => p.id)).toEqual(["VideoLAN.VLC", "main/vlc", "vlc", "Cimbali.pympress"]);
  });
});

describe("jobFor", () => {
  const job = (id: number, status: Job["status"]): Job => ({
    id,
    packageId: "Git.Git",
    name: "Git",
    source: "winget",
    action: "install",
    status,
    progress: null,
    message: null,
    error: null,
    launchTarget: null,
  });

  it("liefert den neuesten Auftrag eines Pakets", () => {
    expect(jobFor([job(1, "failed"), job(2, "running")], "winget", "Git.Git")?.id).toBe(2);
    expect(jobFor([job(1, "failed")], "scoop", "Git.Git")).toBeUndefined();
  });
});
