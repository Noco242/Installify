import { useEffect } from "react";
import { DetailsDrawer } from "./components/DetailsDrawer";
import { AdminPrompt, SearchBar, SelectionBar, Sidebar, Toasts } from "./components/Shell";
import { WhatsNew } from "./components/WhatsNew";
import { useStore } from "./lib/store";
import { DiscoverView } from "./views/DiscoverView";
import { DownloadsView } from "./views/DownloadsView";
import { InstalledView, UpdatesView } from "./views/InstalledViews";
import { SearchView } from "./views/SearchView";
import { SettingsView } from "./views/SettingsView";

export default function App() {
  const view = useStore((s) => s.view);
  const init = useStore((s) => s.init);
  const theme = useStore((s) => s.settings.theme);
  const language = useStore((s) => s.language);

  useEffect(() => {
    void init().then(() => {
      // Im Hintergrund vorladen: "Installiert"-Status auf Karten und Update-Zähler.
      const s = useStore.getState();
      void s.loadInstalled();
      void s.loadUpgrades();
    });
  }, [init]);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    document.documentElement.lang = language;
  }, [theme, language]);

  return (
    <div className="app">
      <Sidebar />
      <main className="main">
        <header className="topbar">
          <SearchBar />
        </header>
        <div className="content">
          {view === "discover" && <DiscoverView />}
          {view === "search" && <SearchView />}
          {view === "installed" && <InstalledView />}
          {view === "updates" && <UpdatesView />}
          {view === "downloads" && <DownloadsView />}
          {view === "settings" && <SettingsView />}
        </div>
      </main>
      <SelectionBar />
      <DetailsDrawer />
      <WhatsNew />
      <AdminPrompt />
      <Toasts />
    </div>
  );
}
