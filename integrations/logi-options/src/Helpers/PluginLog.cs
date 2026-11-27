namespace Loupedeck.InstallifyPlugin
{
    using System;

    // Schreibt ins Protokoll des Logi Plugin Service
    // (%LOCALAPPDATA%\Logi\LogiPluginService\Logs\). Aus dem offiziellen Plugin-Gerüst.
    internal static class PluginLog
    {
        private static PluginLogFile _pluginLogFile;

        public static void Init(PluginLogFile pluginLogFile)
        {
            pluginLogFile.CheckNullArgument(nameof(pluginLogFile));
            PluginLog._pluginLogFile = pluginLogFile;
        }

        public static void Info(String text) => PluginLog._pluginLogFile?.Info(text);

        public static void Warning(String text) => PluginLog._pluginLogFile?.Warning(text);

        public static void Warning(Exception ex, String text) => PluginLog._pluginLogFile?.Warning(ex, text);

        public static void Error(Exception ex, String text) => PluginLog._pluginLogFile?.Error(ex, text);
    }
}
