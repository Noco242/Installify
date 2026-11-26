import { describe, expect, it } from "vitest";
import { pickAlternatives } from "./alternatives";
import { compareVersions, isNewer, notesSince } from "./changelog";
import { groupPackages, isInstalled, rankApps, trustOf, type AppGroup } from "./group";
import { parseError, translateError } from "./i18n";
import { iconCandidates } from "./icons";
import { DEFAULT_FILTER } from "./store";
import type { InstalledPackage, Package, Source } from "./types";
import { applyFilter } from "../views/SearchView";

const pkg = (id: string, name: string, source: Source, extra: Partial<Package> = {}): Package => ({
  id, name, version: "1.0", source, matched: null, ...extra,
});
const inst = (id: string, name: string, source: Source | null): InstalledPackage => ({
  id, name, version: "1", available: null, source,
});
const app = (...options: Package[]): AppGroup => ({ key: `${options[0].source}:${options[0].id}`, name: options[0].name, options });

describe("isInstalled", () => {
  const list = [inst("ARP\\User\\Arm64\\Discord", "Discord", null), inst("Git.Git", "Git", "winget")];

  it("erkennt Programme ohne Quelle am Namen (Discord)", () => {
    expect(isInstalled(list, "Discord.Discord", "winget", "Discord")).toBe(true);
  });

  it("vergleicht IDs ohne Groß-/Kleinschreibung", () => {
    expect(isInstalled(list, "git.git", "winget", "Git")).toBe(true);
  });

  it("verwechselt keine Apps mit Quelle über den Namen", () => {
    expect(isInstalled(list, "main/git", "scoop", "Git")).toBe(false);
    expect(isInstalled(list, "Discord.Canary", "winget", "Discord Canary")).toBe(false);
    expect(isInstalled(null, "Git.Git", "winget", "Git")).toBe(false);
  });
});

describe("Vertrauen und Relevanz", () => {
  it("Katalog-Apps sind empfohlen, viele Downloads sind beliebt", () => {
    expect(trustOf(app(pkg("VideoLAN.VLC", "VLC media player", "winget"))).recommended).toBe(true);
    expect(trustOf(app(pkg("vlc", "VLC", "chocolatey", { downloads: 5_000_000 }))).popular).toBe(true);
    const unknown = trustOf(app(pkg("qwqcode.SubRenamer", "SubRenamer", "winget")));
    expect(unknown.recommended || unknown.popular).toBe(false);
  });

  it("sortiert die offizielle App vor unbekannte Treffer", () => {
    const apps = groupPackages([
      pkg("mmozeiko.wcap", "wcap", "winget", { matched: "Tag: vlc" }),
      pkg("qwqcode.VLCRemote", "VLC Remote", "winget"),
      pkg("VideoLAN.VLC", "VLC media player", "winget"),
      pkg("vlc", "VLC media player", "chocolatey", { downloads: 9_000_000 }),
    ]);
    const ranked = rankApps(apps, "vlc").map((a) => a.options[0].id);
    expect(ranked[0]).toBe("VideoLAN.VLC");
    expect(ranked[ranked.length - 1]).toBe("mmozeiko.wcap");
  });
});

describe("Suchfilter", () => {
  const apps = groupPackages([
    pkg("VideoLAN.VLC", "VLC media player", "winget"),
    pkg("main/vlc", "vlc", "scoop"),
    pkg("mmozeiko.wcap", "wcap", "winget", { matched: "Tag: vlc" }),
    pkg("Some.Player", "Some Player", "winget"),
  ]);

  it("blendet reine Stichwort-Treffer aus und zählt sie", () => {
    const r = applyFilter(apps, "vlc", DEFAULT_FILTER, null);
    expect(r.shown.map((a) => a.name)).toEqual(["VLC media player"]);
    expect(r.hiddenWeak).toBe(2);
  });

  it("filtert nach Quelle und wählt sie auf der Karte vor", () => {
    const r = applyFilter(apps, "vlc", { ...DEFAULT_FILTER, source: "scoop" }, null);
    expect(r.shown).toHaveLength(1);
    expect(r.shown[0].options[0].source).toBe("scoop");
  });

  it("blendet Installiertes aus", () => {
    const r = applyFilter(apps, "vlc", { ...DEFAULT_FILTER, hideInstalled: true }, [inst("VideoLAN.VLC", "VLC", "winget")]);
    expect(r.shown).toHaveLength(0);
  });
});

describe("Chocolatey-Varianten", () => {
  it("gruppiert discord.install mit Discord, nicht mit anderen *.install", () => {
    const groups = groupPackages([
      pkg("Discord.Discord", "Discord", "winget"),
      pkg("discord.install", "Discord", "chocolatey"),
      pkg("git.install", "Git", "chocolatey"),
    ]);
    expect(groups).toHaveLength(2);
    expect(groups[0].options.map((o) => o.source)).toEqual(["winget", "chocolatey"]);
  });
});

describe("Alternativen auf der Startseite", () => {
  it("übernimmt nur Treffer derselben App, je Quelle einen", () => {
    const firefox = app(pkg("Mozilla.Firefox", "Mozilla Firefox", "winget"));
    const found = [
      pkg("firefox-nightly", "Firefox Nightly", "chocolatey"),
      pkg("firefox", "Mozilla Firefox", "chocolatey"),
      pkg("extras/firefox", "firefox", "scoop"),
      pkg("extras/firefox-esr", "firefox-esr", "scoop"),
    ];
    expect(pickAlternatives(firefox, found).map((p) => p.id)).toEqual(["firefox", "extras/firefox"]);
  });
});

describe("Icons", () => {
  it("nimmt den Katalog auch für Varianten wie Google.Chrome.EXE", () => {
    expect(iconCandidates("Google.Chrome.EXE")[0]).toContain("google.com");
  });

  it("nutzt Website und Icon der Quelle, sonst eine geratene Domain", () => {
    expect(iconCandidates("x", { homepage: "https://www.tailscale.com/download" })[0]).toContain("tailscale.com");
    expect(iconCandidates("tailscale", { icon: "https://cdn.example/t.svg" })).toContain("https://cdn.example/t.svg");
    expect(iconCandidates("Tailscale.Tailscale")).toEqual(["https://icons.duckduckgo.com/ip3/tailscale.com.ico"]);
  });

  it("rät nicht bei IDs ohne Quelle und ignoriert unsichere Icons", () => {
    expect(iconCandidates("ARP\\User\\Arm64\\Discord")).toEqual([]);
    expect(iconCandidates("tool", { icon: "http://insecure/x.png" })).toEqual([]);
  });
});

describe("Fehler", () => {
  it("liest Code und Protokoll", () => {
    const log = String.raw`C:\x\DiagOutputDir\a.log`;
    const e = parseError(`code:installer_failed\nlog:${log}`);
    expect(e.code).toBe("installer_failed");
    expect(e.log).toBe(log);
    expect(translateError("de", `code:installer_failed\nlog:${log}`)).toBe("Das Installationsprogramm des Herstellers ist fehlgeschlagen.");
  });

  it("lässt freie Texte durch", () => {
    expect(parseError("Irgendwas (Exit-Code 0x1)")).toEqual({ code: null, text: "Irgendwas (Exit-Code 0x1)", log: null });
    expect(translateError("en", "code:unbekannt")).toBe("code:unbekannt");
  });
});

describe("Was ist neu", () => {
  it("vergleicht Versionen numerisch", () => {
    expect(compareVersions("0.10.0", "0.9.9")).toBe(1);
    expect(compareVersions("1.0", "1.0.0")).toBe(0);
    expect(isNewer("0.2.0", "0.1.0")).toBe(true);
    expect(isNewer("0.2.0", "0.2.0")).toBe(false);
  });

  it("zeigt nur Einträge seit der letzten Version", () => {
    expect(notesSince("0.1.0", "0.2.0").map((n) => n.version)).toEqual(["0.2.0"]);
    expect(notesSince("0.2.0", "0.2.0")).toEqual([]);
  });
});
