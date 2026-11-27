namespace Loupedeck.InstallifyPlugin
{
    using System;
    using System.Text.Json;
    using System.Threading.Tasks;

    // Universelles Plugin (an keine Anwendung gebunden): Die Aktionen stehen in
    // Logi Options+ unter "Installify" und lassen sich auf den Actions Ring, Tasten der
    // MX Master 4 oder die MX Creative Console legen.
    //
    // Haptik: Ereignisse aus Installify werden zu Plugin-Ereignissen; welche
    // Wellenform die MX Master 4 dafür spielt, steht in package/events/extra/eventMapping.yaml.
    public class InstallifyPlugin : Plugin
    {
        // Namen müssen zu package/events/DefaultEventSource.yaml passen.
        internal const String CommandAccepted = "commandAccepted";
        internal const String JobSucceeded = "jobSucceeded";
        internal const String JobFailed = "jobFailed";
        internal const String AllDone = "allDone";
        internal const String UpdatesFound = "updatesFound";
        internal const String NoUpdates = "noUpdates";
        internal const String Unavailable = "installifyUnavailable";

        private Int32 _lastUpdateCount = -1;
        private volatile Boolean _checkRequested;

        public override Boolean UsesApplicationApiOnly => true;

        public override Boolean HasNoApplication => true;

        internal InstallifyClient Client { get; } = new InstallifyClient();

        // Zahl der bekannten Updates; -1 = unbekannt.
        internal Int32 UpdateCount => this._lastUpdateCount;

        // Für Aktionen, die ihren Titel neu zeichnen wollen (z. B. "3 Updates").
        internal event Action StateChanged;

        public InstallifyPlugin()
        {
            PluginLog.Init(this.Log);
        }

        public override void Load()
        {
            this.PluginEvents.AddEvent(CommandAccepted, "Befehl angenommen", "Installify hat den Befehl erhalten");
            this.PluginEvents.AddEvent(JobSucceeded, "Installation/Update fertig", "Ein Auftrag in Installify war erfolgreich");
            this.PluginEvents.AddEvent(JobFailed, "Installation/Update fehlgeschlagen", "Ein Auftrag in Installify ist fehlgeschlagen");
            this.PluginEvents.AddEvent(AllDone, "Alle Aufträge erledigt", "Die Warteschlange ist ohne Fehler abgearbeitet");
            this.PluginEvents.AddEvent(UpdatesFound, "Updates gefunden", "Installify hat neue Updates gefunden");
            this.PluginEvents.AddEvent(NoUpdates, "Keine Updates", "Die Suche nach Updates hat nichts gefunden");
            this.PluginEvents.AddEvent(Unavailable, "Installify nicht erreichbar", "Installify läuft nicht und ließ sich nicht starten");

            this.Client.EventReceived += this.OnInstallifyEvent;
            this.Client.ConnectionChanged += connected =>
            {
                PluginLog.Info(connected ? "Mit Installify verbunden" : "Installify nicht erreichbar");
                if (connected)
                {
                    _ = this.RefreshStatusAsync();
                }
                else
                {
                    // Ohne Verbindung ist die Zahl unbekannt – kein veraltetes "Keine Updates" zeigen.
                    this._lastUpdateCount = -1;
                    this.StateChanged?.Invoke();
                }
            };
            this.Client.Start();
        }

        public override void Unload()
        {
            this.Client.EventReceived -= this.OnInstallifyEvent;
            this.Client.Dispose();
        }

        // Führt eine Methode in Installify aus. Läuft Installify nicht, wird es mit dem
        // passenden Schalter gestartet. Gibt sofort ein kurzes Haptik-Signal zurück.
        internal void Send(String method, String launchFlag)
        {
            if (method == "checkUpdates")
            {
                this._checkRequested = true;
            }
            _ = Task.Run(async () =>
            {
                try
                {
                    if (method == "show")
                    {
                        // Erlaubt Installify, sein Fenster in den Vordergrund zu holen.
                        Win32.AllowSetForegroundWindow(Win32.ASFW_ANY);
                    }
                    var result = await this.Client.RequestAsync(method, TimeSpan.FromMinutes(3));
                    if (result == null && !InstallifyClient.Launch(launchFlag))
                    {
                        this._checkRequested = false;
                        this.Raise(Unavailable);
                        return;
                    }
                    this.Raise(CommandAccepted);
                }
                catch (Exception ex)
                {
                    PluginLog.Error(ex, $"Installify-Befehl {method} fehlgeschlagen");
                    this.Raise(JobFailed);
                }
            });
        }

        // Löst ein Haptik-Ereignis aus und vermerkt es im Plugin-Log.
        private void Raise(String eventName)
        {
            PluginLog.Info($"Haptik-Ereignis {eventName}");
            this.PluginEvents.RaiseEvent(eventName);
        }

        private async Task RefreshStatusAsync()
        {
            try
            {
                var status = await this.Client.RequestAsync("status", TimeSpan.FromSeconds(5));
                if (status is JsonElement s && s.TryGetProperty("updates", out var u))
                {
                    this._lastUpdateCount = u.GetInt32();
                    this.StateChanged?.Invoke();
                }
            }
            catch (Exception ex)
            {
                PluginLog.Warning(ex, "Status von Installify nicht lesbar");
            }
        }

        private void OnInstallifyEvent(JsonElement e)
        {
            switch (e.GetProperty("event").GetString())
            {
                case "jobFinished":
                    var status = e.GetProperty("status").GetString();
                    if (status == "succeeded")
                    {
                        this.Raise(JobSucceeded);
                    }
                    else if (status == "failed")
                    {
                        this.Raise(JobFailed);
                    }
                    break;

                case "queueIdle":
                    // Nach mehreren erfolgreichen Aufträgen zusätzlich ein Abschluss-Signal.
                    if (e.GetProperty("failed").GetInt32() == 0 && e.GetProperty("succeeded").GetInt32() > 1)
                    {
                        this.Raise(AllDone);
                    }
                    break;

                case "updatesChanged":
                    var count = e.GetProperty("count").GetInt32();
                    var requested = this._checkRequested;
                    this._checkRequested = false;
                    // Hintergrundprüfungen melden sich nur, wenn es mehr Updates geworden sind.
                    if (count > 0 && (requested || count > this._lastUpdateCount))
                    {
                        this.Raise(UpdatesFound);
                    }
                    else if (count == 0 && requested)
                    {
                        this.Raise(NoUpdates);
                    }
                    this._lastUpdateCount = count;
                    this.StateChanged?.Invoke();
                    break;
            }
        }
    }

    internal static class Win32
    {
        internal const Int32 ASFW_ANY = -1;

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        internal static extern Boolean AllowSetForegroundWindow(Int32 processId);
    }
}
