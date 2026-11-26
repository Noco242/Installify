// Kuratierte Startseite. Alle IDs sind winget-Paket-IDs
// (geprüft mit scripts/verify-catalog.ps1).

import type { TranslationKey } from "./i18n";

export interface CatalogApp {
  id: string;
  name: string;
  /** Domain für das Icon. */
  domain: string;
  de: string;
  en: string;
}

export interface Category {
  key: TranslationKey;
  icon: string;
  apps: CatalogApp[];
}

const app = (id: string, name: string, domain: string, de: string, en: string): CatalogApp => ({ id, name, domain, de, en });

export const CATEGORIES: Category[] = [
  {
    key: "cat.browsers",
    icon: "Globe",
    apps: [
      app("Mozilla.Firefox", "Firefox", "firefox.com", "Schneller, privater Browser", "Fast, private browser"),
      app("Google.Chrome", "Google Chrome", "google.com", "Browser von Google", "Google's web browser"),
      app("Brave.Brave", "Brave", "brave.com", "Browser mit Werbeblocker", "Browser with built-in ad blocker"),
      app("Vivaldi.Vivaldi", "Vivaldi", "vivaldi.com", "Extrem anpassbarer Browser", "Highly customizable browser"),
      app("Opera.Opera", "Opera", "opera.com", "Browser mit integriertem VPN", "Browser with built-in VPN"),
      app("TorProject.TorBrowser", "Tor Browser", "torproject.org", "Anonym surfen", "Browse anonymously"),
    ],
  },
  {
    key: "cat.communication",
    icon: "MessageCircle",
    apps: [
      app("Discord.Discord", "Discord", "discord.com", "Sprach- und Text-Chat", "Voice and text chat"),
      app("SlackTechnologies.Slack", "Slack", "slack.com", "Team-Kommunikation", "Team messaging"),
      app("Zoom.Zoom", "Zoom", "zoom.us", "Videokonferenzen", "Video meetings"),
      app("Telegram.TelegramDesktop", "Telegram", "telegram.org", "Schneller Messenger", "Fast messenger"),
      app("OpenWhisperSystems.Signal", "Signal", "signal.org", "Verschlüsselter Messenger", "Encrypted messenger"),
      app("Mozilla.Thunderbird", "Thunderbird", "thunderbird.net", "E-Mail-Programm", "Email client"),
    ],
  },
  {
    key: "cat.media",
    icon: "Music",
    apps: [
      app("VideoLAN.VLC", "VLC media player", "videolan.org", "Spielt einfach alles ab", "Plays everything"),
      app("Spotify.Spotify", "Spotify", "spotify.com", "Musik-Streaming", "Music streaming"),
      app("OBSProject.OBSStudio", "OBS Studio", "obsproject.com", "Aufnehmen und streamen", "Record and stream"),
      app("HandBrake.HandBrake", "HandBrake", "handbrake.fr", "Videos umwandeln", "Video transcoder"),
      app("Audacity.Audacity", "Audacity", "audacityteam.org", "Audio-Editor", "Audio editor"),
      app("Plex.Plex", "Plex", "plex.tv", "Deine Medienbibliothek", "Your media library"),
    ],
  },
  {
    key: "cat.creative",
    icon: "Palette",
    apps: [
      app("GIMP.GIMP.3", "GIMP", "gimp.org", "Bildbearbeitung", "Image editor"),
      app("KDE.Krita", "Krita", "krita.org", "Digitales Malen", "Digital painting"),
      app("Inkscape.Inkscape", "Inkscape", "inkscape.org", "Vektorgrafik", "Vector graphics"),
      app("BlenderFoundation.Blender", "Blender", "blender.org", "3D-Erstellung", "3D creation suite"),
      app("darktable.darktable", "darktable", "darktable.org", "RAW-Fotoentwicklung", "RAW photo workflow"),
      app("Figma.Figma", "Figma", "figma.com", "Interface-Design", "Interface design"),
    ],
  },
  {
    key: "cat.development",
    icon: "Code",
    apps: [
      app("Microsoft.VisualStudioCode", "Visual Studio Code", "code.visualstudio.com", "Code-Editor", "Code editor"),
      app("Git.Git", "Git", "git-scm.com", "Versionsverwaltung", "Version control"),
      app("OpenJS.NodeJS.LTS", "Node.js LTS", "nodejs.org", "JavaScript-Laufzeit", "JavaScript runtime"),
      app("Python.Python.3.13", "Python 3.13", "python.org", "Programmiersprache", "Programming language"),
      app("Docker.DockerDesktop", "Docker Desktop", "docker.com", "Container", "Containers"),
      app("JetBrains.Toolbox", "JetBrains Toolbox", "jetbrains.com", "Alle JetBrains-IDEs", "All JetBrains IDEs"),
      app("Postman.Postman", "Postman", "postman.com", "APIs testen", "API testing"),
      app("Microsoft.WindowsTerminal", "Windows Terminal", "microsoft.com", "Modernes Terminal", "Modern terminal"),
    ],
  },
  {
    key: "cat.gaming",
    icon: "Gamepad2",
    apps: [
      app("Valve.Steam", "Steam", "steampowered.com", "Die größte Spiele-Plattform", "The biggest game store"),
      app("EpicGames.EpicGamesLauncher", "Epic Games", "epicgames.com", "Wöchentlich Gratis-Spiele", "Free games every week"),
      app("GOG.Galaxy", "GOG Galaxy", "gog.com", "DRM-freie Spiele", "DRM-free games"),
      app("Ubisoft.Connect", "Ubisoft Connect", "ubisoft.com", "Ubisoft-Spiele", "Ubisoft games"),
      app("ElectronicArts.EADesktop", "EA app", "ea.com", "EA-Spiele", "EA games"),
      app("PrismLauncher.PrismLauncher", "Prism Launcher", "prismlauncher.org", "Minecraft-Launcher", "Minecraft launcher"),
    ],
  },
  {
    key: "cat.productivity",
    icon: "Briefcase",
    apps: [
      app("TheDocumentFoundation.LibreOffice", "LibreOffice", "libreoffice.org", "Kostenloses Office-Paket", "Free office suite"),
      app("Obsidian.Obsidian", "Obsidian", "obsidian.md", "Notizen als Wissensnetz", "Linked notes"),
      app("Notion.Notion", "Notion", "notion.so", "Notizen und Wikis", "Notes and wikis"),
      app("Adobe.Acrobat.Reader.64-bit", "Adobe Acrobat Reader", "adobe.com", "PDFs lesen", "Read PDFs"),
      app("SumatraPDF.SumatraPDF", "SumatraPDF", "sumatrapdfreader.org", "Schlanker PDF-Leser", "Lightweight PDF reader"),
      app("DigitalScholar.Zotero", "Zotero", "zotero.org", "Literatur verwalten", "Manage references"),
    ],
  },
  {
    key: "cat.utilities",
    icon: "Wrench",
    apps: [
      app("7zip.7zip", "7-Zip", "7-zip.org", "Archive packen und entpacken", "File archiver"),
      app("Microsoft.PowerToys", "PowerToys", "microsoft.com", "Werkzeuge für Power-User", "Power-user tools"),
      app("voidtools.Everything", "Everything", "voidtools.com", "Dateien sofort finden", "Instant file search"),
      app("Notepad++.Notepad++", "Notepad++", "notepad-plus-plus.org", "Texteditor", "Text editor"),
      app("ShareX.ShareX", "ShareX", "getsharex.com", "Screenshots und Aufnahmen", "Screenshots and recording"),
      app("WinDirStat.WinDirStat", "WinDirStat", "windirstat.net", "Speicherfresser finden", "Disk usage analyzer"),
      app("Rufus.Rufus", "Rufus", "rufus.ie", "Bootfähige USB-Sticks", "Bootable USB drives"),
      app("AnyDesk.AnyDesk", "AnyDesk", "anydesk.com", "Fernwartung", "Remote desktop"),
    ],
  },
  {
    key: "cat.security",
    icon: "Shield",
    apps: [
      app("Bitwarden.Bitwarden", "Bitwarden", "bitwarden.com", "Passwort-Manager", "Password manager"),
      app("KeePassXCTeam.KeePassXC", "KeePassXC", "keepassxc.org", "Offline-Passwort-Manager", "Offline password manager"),
      app("Malwarebytes.Malwarebytes", "Malwarebytes", "malwarebytes.com", "Schadsoftware entfernen", "Malware removal"),
      app("Proton.ProtonVPN", "Proton VPN", "protonvpn.com", "Sicheres VPN", "Secure VPN"),
      app("WireGuard.WireGuard", "WireGuard", "wireguard.com", "Schnelles VPN-Protokoll", "Fast VPN tunnel"),
      app("Tailscale.Tailscale", "Tailscale", "tailscale.com", "Privates Netzwerk", "Private network"),
    ],
  },
];

export const FEATURED: string[] = [
  "Mozilla.Firefox",
  "Discord.Discord",
  "VideoLAN.VLC",
  "Valve.Steam",
  "Microsoft.VisualStudioCode",
  "7zip.7zip",
  "Spotify.Spotify",
  "Obsidian.Obsidian",
];

const byId = new Map(CATEGORIES.flatMap((c) => c.apps).map((a) => [a.id.toLowerCase(), a]));

export function catalogApp(id: string): CatalogApp | undefined {
  return byId.get(id.toLowerCase());
}

/** Katalog-Eintrag auch für Varianten wie "Google.Chrome.EXE" oder "Discord.Discord.arm64". */
export function findCatalogApp(id: string): CatalogApp | undefined {
  const exact = catalogApp(id);
  if (exact) return exact;
  const lower = id.toLowerCase();
  for (const [key, app] of byId) if (lower.startsWith(`${key}.`)) return app;
  return undefined;
}
