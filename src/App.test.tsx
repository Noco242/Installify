import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeAll, describe, expect, it } from "vitest";
import App from "./App";
import { setBackend } from "./lib/api";
import { createMockBackend } from "./lib/mock";
import { useStore } from "./lib/store";
import { DEFAULT_SETTINGS } from "./lib/types";

// Ein schnelles Mock-Backend: keine künstliche Wartezeit, Fortschritt alle 5 ms.
beforeAll(async () => {
  const backend = createMockBackend({ delayMs: 0, stepMs: 5 });
  // jsdom meldet "en-US" als Systemsprache; die Tests prüfen die deutschen Texte.
  await backend.saveSettings({ ...DEFAULT_SETTINGS, language: "de" });
  setBackend(backend);
});

let firstRender = true;

async function renderApp() {
  const user = userEvent.setup();
  // Der Store lebt über die Tests hinweg; Ansicht zurücksetzen.
  useStore.setState({ view: "discover", query: "", selection: {}, toasts: [] });
  render(<App />);
  if (firstRender) {
    // Beim ersten Start fragt Installify nach Adminrechten.
    firstRender = false;
    const dialog = await screen.findByRole("dialog", { name: /Adminrechte/ });
    await user.click(within(dialog).getByRole("button", { name: "Ohne Adminrechte fortfahren" }));
  }
  return user;
}

describe("Installify", () => {
  it("zeigt die Startseite mit Kategorien", async () => {
    await renderApp();
    expect(screen.getByRole("heading", { name: "Entdecken", level: 1 })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Browser", level: 2 })).toBeInTheDocument();
    expect(screen.getAllByRole("article", { name: "Firefox" }).length).toBeGreaterThan(0);
  });

  it("sucht, installiert und bietet danach Öffnen an", async () => {
    const user = await renderApp();
    await user.type(screen.getByLabelText(/Apps suchen/), "vlc{Enter}");

    const card = await screen.findByRole("article", { name: "VLC media player" });
    expect(screen.getByRole("heading", { name: /1 Ergebnis für „vlc“/ })).toBeInTheDocument();

    await user.click(within(card).getByRole("button", { name: /Installieren/ }));
    expect(await screen.findByText("VLC media player wurde zur Warteschlange hinzugefügt.")).toBeInTheDocument();

    // Nach Abschluss: Toast mit Öffnen-Knopf und Öffnen auf der Karte.
    expect(await screen.findByText("VLC media player wurde installiert.")).toBeInTheDocument();
    await waitFor(() => expect(within(card).getByRole("button", { name: /Öffnen/ })).toBeInTheDocument());
    expect(screen.getAllByText("VLC media player wurde installiert.")).toHaveLength(1);
  });

  it("zeigt eine App aus mehreren Quellen als eine Karte mit Quellenauswahl", async () => {
    const user = await renderApp();
    await user.type(screen.getByLabelText(/Apps suchen/), "git{Enter}");

    const cards = await screen.findAllByRole("article");
    expect(cards).toHaveLength(1);
    const card = within(cards[0]);
    expect(card.getByRole("heading", { name: "Git" })).toBeInTheDocument();

    const picker = card.getByRole("combobox", { name: "Installieren über" });
    expect(within(picker).getAllByRole("option").map((o) => o.textContent)).toEqual([
      "winget · 2.47.1",
      "Scoop · 2.46.2",
      "Chocolatey · 2.47.0",
    ]);

    // Über Scoop installieren.
    await user.selectOptions(picker, "scoop");
    await user.click(card.getByRole("button", { name: /Installieren$/ }));
    await waitFor(() =>
      expect(useStore.getState().jobs.some((j) => j.packageId === "main/git" && j.source === "scoop")).toBe(true),
    );

    // Detailansicht bietet dieselbe Auswahl und übernimmt die Quelle aus der Karte.
    await user.click(card.getByRole("heading", { name: "Git" }));
    const drawer = await screen.findByRole("dialog", { name: "Git" });
    const options = within(drawer).getAllByRole("radio");
    expect(options).toHaveLength(3);
    expect(within(drawer).getByRole("radio", { checked: true })).toHaveTextContent("Scoop");
    await user.keyboard("{Escape}");
  });

  it("installiert mehrere ausgewählte Apps auf einmal", async () => {
    const user = await renderApp();
    const steam = screen.getAllByRole("article", { name: "Steam" })[0];
    const zip = screen.getAllByRole("article", { name: "7-Zip" })[0];
    await user.click(within(steam).getByRole("button", { name: "Auswählen" }));
    await user.click(within(zip).getByRole("button", { name: "Auswählen" }));

    await user.click(screen.getByRole("button", { name: "2 installieren" }));
    expect(await screen.findByText("2 Apps wurden zur Warteschlange hinzugefügt.")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /Downloads/ }));
    expect(await screen.findByRole("heading", { name: "Downloads & Warteschlange" })).toBeInTheDocument();
    await waitFor(() => {
      const done = useStore.getState().jobs.filter((j) => ["Valve.Steam", "7zip.7zip"].includes(j.packageId) && j.status === "succeeded");
      expect(done).toHaveLength(2);
    });
    expect(screen.getAllByText(/Installieren · Fertig/).length).toBeGreaterThanOrEqual(2);
  });

  it("zeigt Updates und aktualisiert alle", async () => {
    const user = await renderApp();
    await user.click(screen.getByRole("button", { name: /Updates/ }));
    await user.click(await screen.findByRole("button", { name: /Alle aktualisieren \(1\)/ }));
    expect(await screen.findByText("Git wurde aktualisiert.")).toBeInTheDocument();
    await waitFor(() => expect(screen.getByText(/Alles aktuell/)).toBeInTheDocument());
  });

  it("wechselt die Sprache auf Englisch", async () => {
    const user = await renderApp();
    await user.click(screen.getByRole("button", { name: /Einstellungen/ }));
    await user.click(screen.getByRole("radio", { name: "English" }));
    expect(await screen.findByRole("heading", { name: "Settings", level: 1 })).toBeInTheDocument();
    await act(() => useStore.getState().updateSettings({ language: "de" }));
  });
});
