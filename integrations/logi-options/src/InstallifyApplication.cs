namespace Loupedeck.InstallifyPlugin
{
    using System;

    // Vom Plugin-Gerüst verlangt. Das Plugin ist universell (HasNoApplication),
    // deshalb ist es an keinen Prozess gebunden – Installify läuft meist unsichtbar
    // im Hintergrund, die Aktionen sollen immer verfügbar sein.
    public class InstallifyApplication : ClientApplication
    {
        protected override String GetProcessName() => "";

        protected override String GetBundleName() => "";

        public override ClientApplicationStatus GetApplicationStatus() => ClientApplicationStatus.Unknown;
    }
}
