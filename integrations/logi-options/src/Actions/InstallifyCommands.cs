namespace Loupedeck.InstallifyPlugin
{
    using System;

    // Die drei Aktionen für Actions Ring und Maustasten. Sie erscheinen in Logi Options+
    // unter "Installify". Jede Klasse, die von PluginDynamicCommand erbt, findet der
    // Logi Plugin Service selbst.

    public class OpenInstallifyCommand : PluginDynamicCommand
    {
        public OpenInstallifyCommand()
            : base(displayName: "Installify öffnen", description: "Zeigt das Fenster von Installify", groupName: "Installify")
        {
        }

        protected override void RunCommand(String actionParameter) =>
            ((InstallifyPlugin)this.Plugin).Send("show", "--show");
    }

    public class CheckUpdatesCommand : PluginDynamicCommand
    {
        public CheckUpdatesCommand()
            : base(displayName: "Nach Updates suchen", description: "Installify sucht nach Updates; die Maus meldet das Ergebnis", groupName: "Installify")
        {
        }

        protected override void RunCommand(String actionParameter) =>
            ((InstallifyPlugin)this.Plugin).Send("checkUpdates", "--check-updates");
    }

    public class InstallUpdatesCommand : PluginDynamicCommand
    {
        public InstallUpdatesCommand()
            : base(displayName: "Alle Updates installieren", description: "Stellt alle verfügbaren Updates in die Warteschlange", groupName: "Installify")
        {
        }

        protected override Boolean OnLoad()
        {
            ((InstallifyPlugin)this.Plugin).StateChanged += this.ActionImageChanged;
            return true;
        }

        protected override Boolean OnUnload()
        {
            ((InstallifyPlugin)this.Plugin).StateChanged -= this.ActionImageChanged;
            return true;
        }

        protected override void RunCommand(String actionParameter) =>
            ((InstallifyPlugin)this.Plugin).Send("installUpdates", "--install-updates");

        // Zeigt die Zahl der Updates an, sobald Installify sie gemeldet hat.
        protected override String GetCommandDisplayName(String actionParameter, PluginImageSize imageSize)
        {
            var count = ((InstallifyPlugin)this.Plugin).UpdateCount;
            return count switch
            {
                < 0 => "Alle Updates installieren",
                0 => "Keine Updates",
                1 => "1 Update installieren",
                _ => $"{count} Updates installieren",
            };
        }
    }
}
