// Übersetzungen (Deutsch + Englisch). Die Sprache folgt dem System, außer sie
// ist in den Einstellungen festgelegt.

import type { Language } from "./types";

const de = {
  "nav.discover": "Entdecken",
  "nav.installed": "Installiert",
  "nav.updates": "Updates",
  "nav.downloads": "Downloads",
  "nav.settings": "Einstellungen",

  "search.placeholder": "Apps suchen – z. B. Firefox, VLC, Discord …",
  "search.results": "{count} Ergebnisse für „{query}“",
  "search.resultOne": "1 Ergebnis für „{query}“",
  "search.searching": "Suche in allen Quellen …",
  "search.empty": "Nichts gefunden für „{query}“.",
  "search.emptyHint": "Versuch einen anderen Begriff oder aktiviere weitere Quellen in den Einstellungen.",
  "search.sourceError": "{source} konnte nicht durchsucht werden: {message}",
  "search.allSources": "Alle Quellen",

  "home.title": "Entdecken",
  "home.subtitle": "Tausende Apps aus winget, Microsoft Store, Chocolatey und Scoop – mit einem Klick installiert.",
  "home.featured": "Beliebt",

  "cat.browsers": "Browser",
  "cat.communication": "Kommunikation",
  "cat.media": "Musik & Video",
  "cat.creative": "Kreativ",
  "cat.development": "Entwicklung",
  "cat.gaming": "Gaming",
  "cat.productivity": "Produktivität",
  "cat.utilities": "Werkzeuge",
  "cat.security": "Sicherheit",

  "action.install": "Installieren",
  "action.upgrade": "Aktualisieren",
  "action.uninstall": "Deinstallieren",
  "action.open": "Öffnen",
  "action.cancel": "Abbrechen",
  "action.retry": "Erneut versuchen",
  "action.details": "Details",
  "action.website": "Website",
  "action.close": "Schließen",
  "action.refresh": "Aktualisieren",
  "action.clearFinished": "Erledigte entfernen",
  "action.installSelected": "{count} installieren",
  "action.upgradeAll": "Alle aktualisieren ({count})",
  "action.clearSelection": "Auswahl aufheben",
  "action.select": "Auswählen",

  "status.queued": "Wartet",
  "status.running": "Läuft",
  "status.succeeded": "Fertig",
  "status.failed": "Fehlgeschlagen",
  "status.cancelled": "Abgebrochen",
  "status.installing": "Wird installiert …",
  "status.upgrading": "Wird aktualisiert …",
  "status.uninstalling": "Wird deinstalliert …",
  "status.installed": "Installiert",
  "status.inQueue": "In Warteschlange",

  "jobs.title": "Downloads & Warteschlange",
  "jobs.empty": "Keine Aufträge. Installierte Apps erscheinen hier.",
  "jobs.done.install": "{name} wurde installiert.",
  "jobs.done.upgrade": "{name} wurde aktualisiert.",
  "jobs.done.uninstall": "{name} wurde deinstalliert.",
  "jobs.failed": "{name}: {error}",

  "installed.title": "Installierte Apps",
  "installed.filter": "Installierte Apps filtern …",
  "installed.count": "{count} Apps",
  "installed.loading": "Installierte Apps werden ermittelt …",
  "installed.empty": "Keine installierten Apps gefunden.",
  "installed.unmanaged": "Nicht verwaltet",

  "updates.title": "Updates",
  "updates.checking": "Suche nach Updates …",
  "updates.none": "Alles aktuell! 🎉",
  "updates.count": "{count} Updates verfügbar",

  "details.publisher": "Herausgeber",
  "details.version": "Version",
  "details.license": "Lizenz",
  "details.source": "Quelle",
  "details.id": "Paket-ID",
  "details.tags": "Schlagwörter",
  "details.noDescription": "Keine Beschreibung vorhanden.",
  "details.loading": "Details werden geladen …",
  "details.releaseNotes": "Versionshinweise",
  "details.installVia": "Installieren über",

  "settings.title": "Einstellungen",
  "settings.language": "Sprache",
  "settings.language.system": "Systemsprache",
  "settings.theme": "Erscheinungsbild",
  "settings.theme.system": "System",
  "settings.theme.light": "Hell",
  "settings.theme.dark": "Dunkel",
  "settings.sources": "Paketquellen",
  "settings.sourcesHint": "In diesen Quellen wird gesucht.",
  "settings.notInstalled": "Nicht installiert",
  "settings.setup": "Einrichten",
  "settings.needsAdmin": "braucht Adminrechte",
  "settings.behavior": "Verhalten",
  "settings.autoLaunch": "Apps nach der Installation automatisch öffnen",
  "settings.notifications": "Benachrichtigung, wenn eine Installation fertig ist",
  "settings.elevation": "Adminrechte",
  "settings.elevation.ask": "Beim Start fragen",
  "settings.elevation.always": "Immer als Administrator starten",
  "settings.elevation.never": "Nie fragen",
  "settings.elevationHint":
    "Viele Installer brauchen Adminrechte. Startet Installify einmal als Administrator, laufen alle Installationen ohne weitere Abfrage durch.",
  "settings.about": "Über Installify",
  "settings.version": "Version {version}",
  "settings.saved": "Gespeichert",

  "admin.title": "Adminrechte für stille Installationen",
  "admin.body":
    "Viele Programme brauchen zum Installieren Adminrechte. Ohne sie fragt Windows bei fast jeder Installation einzeln nach. Startest du Installify jetzt einmal als Administrator, laufen alle Installationen ohne weitere Abfrage im Hintergrund.",
  "admin.note": "Programme, die du über Installify öffnest, starten trotzdem mit normalen Rechten.",
  "admin.relaunch": "Als Administrator neu starten",
  "admin.continue": "Ohne Adminrechte fortfahren",
  "admin.remember": "Entscheidung merken",
  "admin.badge": "Administrator",
  "admin.badgeOff": "Ohne Adminrechte",
  "admin.denied": "Der Neustart als Administrator wurde abgebrochen.",
  "admin.busy": "Bitte warte, bis die laufende Installation fertig ist.",

  "error.not_found": "Paket wurde nicht gefunden.",
  "error.already_installed": "Ist bereits installiert.",
  "error.no_applicable_update": "Kein passendes Update gefunden.",
  "error.reboot_required": "Ein Neustart ist erforderlich.",
  "error.in_use": "Das Programm wird gerade verwendet. Bitte schließe es und versuch es erneut.",
  "error.cancelled": "Vom Installer abgebrochen.",
  "error.admin_required": "Dafür sind Adminrechte nötig. Starte Installify als Administrator.",
  "error.generic": "Unbekannter Fehler",
  "error.noLaunch": "Kein Startmenü-Eintrag für diese App gefunden.",

  "source.winget": "winget",
  "source.msstore": "Microsoft Store",
  "source.chocolatey": "Chocolatey",
  "source.scoop": "Scoop",
  "source.local": "Lokal",

  "toast.queued": "{name} wurde zur Warteschlange hinzugefügt.",
  "toast.queuedMany": "{count} Apps wurden zur Warteschlange hinzugefügt.",
};

export type TranslationKey = keyof typeof de;

const en: Record<TranslationKey, string> = {
  "nav.discover": "Discover",
  "nav.installed": "Installed",
  "nav.updates": "Updates",
  "nav.downloads": "Downloads",
  "nav.settings": "Settings",

  "search.placeholder": "Search apps – e.g. Firefox, VLC, Discord …",
  "search.results": "{count} results for “{query}”",
  "search.resultOne": "1 result for “{query}”",
  "search.searching": "Searching all sources …",
  "search.empty": "Nothing found for “{query}”.",
  "search.emptyHint": "Try a different term or enable more sources in settings.",
  "search.sourceError": "Could not search {source}: {message}",
  "search.allSources": "All sources",

  "home.title": "Discover",
  "home.subtitle": "Thousands of apps from winget, Microsoft Store, Chocolatey and Scoop – installed with one click.",
  "home.featured": "Popular",

  "cat.browsers": "Browsers",
  "cat.communication": "Communication",
  "cat.media": "Music & Video",
  "cat.creative": "Creative",
  "cat.development": "Development",
  "cat.gaming": "Gaming",
  "cat.productivity": "Productivity",
  "cat.utilities": "Utilities",
  "cat.security": "Security",

  "action.install": "Install",
  "action.upgrade": "Update",
  "action.uninstall": "Uninstall",
  "action.open": "Open",
  "action.cancel": "Cancel",
  "action.retry": "Retry",
  "action.details": "Details",
  "action.website": "Website",
  "action.close": "Close",
  "action.refresh": "Refresh",
  "action.clearFinished": "Clear finished",
  "action.installSelected": "Install {count}",
  "action.upgradeAll": "Update all ({count})",
  "action.clearSelection": "Clear selection",
  "action.select": "Select",

  "status.queued": "Queued",
  "status.running": "Running",
  "status.succeeded": "Done",
  "status.failed": "Failed",
  "status.cancelled": "Cancelled",
  "status.installing": "Installing …",
  "status.upgrading": "Updating …",
  "status.uninstalling": "Uninstalling …",
  "status.installed": "Installed",
  "status.inQueue": "Queued",

  "jobs.title": "Downloads & queue",
  "jobs.empty": "No jobs yet. Apps you install show up here.",
  "jobs.done.install": "{name} has been installed.",
  "jobs.done.upgrade": "{name} has been updated.",
  "jobs.done.uninstall": "{name} has been uninstalled.",
  "jobs.failed": "{name}: {error}",

  "installed.title": "Installed apps",
  "installed.filter": "Filter installed apps …",
  "installed.count": "{count} apps",
  "installed.loading": "Looking up installed apps …",
  "installed.empty": "No installed apps found.",
  "installed.unmanaged": "Not managed",

  "updates.title": "Updates",
  "updates.checking": "Checking for updates …",
  "updates.none": "Everything is up to date! 🎉",
  "updates.count": "{count} updates available",

  "details.publisher": "Publisher",
  "details.version": "Version",
  "details.license": "License",
  "details.source": "Source",
  "details.id": "Package ID",
  "details.tags": "Tags",
  "details.noDescription": "No description available.",
  "details.loading": "Loading details …",
  "details.releaseNotes": "Release notes",
  "details.installVia": "Install via",

  "settings.title": "Settings",
  "settings.language": "Language",
  "settings.language.system": "System language",
  "settings.theme": "Appearance",
  "settings.theme.system": "System",
  "settings.theme.light": "Light",
  "settings.theme.dark": "Dark",
  "settings.sources": "Package sources",
  "settings.sourcesHint": "Searches include these sources.",
  "settings.notInstalled": "Not installed",
  "settings.setup": "Set up",
  "settings.needsAdmin": "needs admin rights",
  "settings.behavior": "Behavior",
  "settings.autoLaunch": "Open apps automatically after installing",
  "settings.notifications": "Notify me when an installation finishes",
  "settings.elevation": "Admin rights",
  "settings.elevation.ask": "Ask on startup",
  "settings.elevation.always": "Always start as administrator",
  "settings.elevation.never": "Never ask",
  "settings.elevationHint":
    "Many installers need admin rights. Start Installify as administrator once and every installation runs without further prompts.",
  "settings.about": "About Installify",
  "settings.version": "Version {version}",
  "settings.saved": "Saved",

  "admin.title": "Admin rights for silent installs",
  "admin.body":
    "Many programs need admin rights to install. Without them, Windows asks for every single installation. Restart Installify as administrator once and all installations run silently in the background.",
  "admin.note": "Apps you open from Installify still start with normal rights.",
  "admin.relaunch": "Restart as administrator",
  "admin.continue": "Continue without admin rights",
  "admin.remember": "Remember my choice",
  "admin.badge": "Administrator",
  "admin.badgeOff": "No admin rights",
  "admin.denied": "Restarting as administrator was cancelled.",
  "admin.busy": "Please wait until the running installation is done.",

  "error.not_found": "Package not found.",
  "error.already_installed": "Already installed.",
  "error.no_applicable_update": "No applicable update found.",
  "error.reboot_required": "A restart is required.",
  "error.in_use": "The program is in use. Please close it and try again.",
  "error.cancelled": "Cancelled by the installer.",
  "error.admin_required": "This needs admin rights. Restart Installify as administrator.",
  "error.generic": "Unknown error",
  "error.noLaunch": "No Start menu entry found for this app.",

  "source.winget": "winget",
  "source.msstore": "Microsoft Store",
  "source.chocolatey": "Chocolatey",
  "source.scoop": "Scoop",
  "source.local": "Local",

  "toast.queued": "{name} was added to the queue.",
  "toast.queuedMany": "{count} apps were added to the queue.",
};

export const dictionaries: Record<Language, Record<TranslationKey, string>> = { de, en };

export function systemLanguage(): Language {
  const lang = typeof navigator !== "undefined" ? navigator.language : "de";
  return lang.toLowerCase().startsWith("de") ? "de" : "en";
}

export function translate(lang: Language, key: TranslationKey, vars?: Record<string, string | number>): string {
  const template = dictionaries[lang][key] ?? dictionaries.de[key] ?? key;
  if (!vars) return template;
  return template.replace(/\{(\w+)\}/g, (_, name: string) => (name in vars ? String(vars[name]) : `{${name}}`));
}

/** Wandelt einen Fehler aus dem Backend (`code:<schlüssel>` oder Klartext) in Text um. */
export function translateError(lang: Language, error: string | null): string {
  if (!error) return translate(lang, "error.generic");
  if (error.startsWith("code:")) {
    const key = `error.${error.slice(5)}` as TranslationKey;
    if (key in dictionaries[lang]) return translate(lang, key);
  }
  return error;
}
