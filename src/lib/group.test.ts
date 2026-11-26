import { describe, expect, it } from "vitest";
import { groupPackages, matchKeys } from "./group";
import type { Package } from "./types";

const pkg = (id: string, name: string, source: Package["source"], version: string | null = "1.0"): Package => ({
  id,
  name,
  version,
  source,
  matched: null,
});

describe("groupPackages", () => {
  it("fasst dieselbe App aus allen Quellen zu einer Karte zusammen", () => {
    const groups = groupPackages([
      pkg("git", "git", "chocolatey"),
      pkg("Git.Git", "Git", "winget"),
      pkg("main/git", "git", "scoop"),
    ]);
    expect(groups).toHaveLength(1);
    expect(groups[0].name).toBe("Git");
    expect(groups[0].options.map((o) => o.source)).toEqual(["winget", "scoop", "chocolatey"]);
  });

  it("erkennt die App am ID-Ende, auch wenn die Namen abweichen", () => {
    const groups = groupPackages([pkg("Mozilla.Firefox", "Mozilla Firefox (en-US)", "winget"), pkg("firefox", "firefox", "chocolatey")]);
    expect(groups).toHaveLength(1);
    expect(groups[0].name).toBe("Mozilla Firefox (en-US)");
  });

  it("hält Sprachvarianten und verschiedene Apps getrennt", () => {
    const groups = groupPackages([
      pkg("Mozilla.Firefox", "Mozilla Firefox (en-US)", "winget"),
      pkg("Mozilla.Firefox.ach", "Mozilla Firefox (ach)", "winget"),
      pkg("VideoLAN.VLC", "VLC media player", "winget"),
    ]);
    expect(groups).toHaveLength(3);
  });

  it("nimmt pro Quelle nur ein Paket in eine Gruppe", () => {
    const groups = groupPackages([pkg("git", "git", "chocolatey"), pkg("git.install", "git", "chocolatey")]);
    expect(groups).toHaveLength(2);
  });

  it("behält die Reihenfolge der Suchtreffer bei", () => {
    const groups = groupPackages([pkg("VideoLAN.VLC", "VLC media player", "winget"), pkg("Git.Git", "Git", "winget")]);
    expect(groups.map((g) => g.name)).toEqual(["VLC media player", "Git"]);
  });

  it("ignoriert nichtssagende Store-IDs und zu kurze Schlüssel", () => {
    expect(matchKeys(pkg("9NCBCSZSJRSB", "Spotify - Music and Podcasts", "msstore"))).toEqual(["spotifymusicandpodcasts"]);
    expect(matchKeys(pkg("X.Go", "Go", "winget"))).toEqual([]);
  });
});
