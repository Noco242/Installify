namespace Loupedeck.InstallifyPlugin
{
    using System;
    using System.Diagnostics;
    using System.IO;
    using System.IO.Pipes;
    using System.Text;
    using System.Text.Json;
    using System.Threading;
    using System.Threading.Tasks;

    // Spricht mit Installify über die Named Pipe "installify-<benutzer>".
    // Protokoll (JSON, eine Nachricht pro Zeile) siehe crates/installify-core/src/remote.rs:
    //   → {"id":1,"method":"installUpdates"}
    //   ← {"id":1,"ok":true,"result":{"queued":3}}
    //   ← {"event":"jobFinished","jobId":7,"name":"Git","action":"upgrade","status":"succeeded"}
    //
    // Anfragen nutzen jeweils eine kurze eigene Verbindung; eine zweite, dauerhafte
    // Verbindung abonniert die Ereignisse und baut sich bei Bedarf neu auf.
    internal sealed class InstallifyClient : IDisposable
    {
        private static readonly TimeSpan ConnectTimeout = TimeSpan.FromSeconds(2);
        private static readonly TimeSpan ReconnectDelay = TimeSpan.FromSeconds(5);
        private static readonly UTF8Encoding Utf8 = new UTF8Encoding(false);

        private readonly CancellationTokenSource _cts = new CancellationTokenSource();
        private Int32 _nextId;

        // Ein Ereignis von Installify (die ganze JSON-Zeile).
        public event Action<JsonElement> EventReceived;

        // true: Ereignis-Verbindung steht, false: Installify nicht erreichbar.
        public event Action<Boolean> ConnectionChanged;

        public Boolean IsConnected { get; private set; }

        public void Start() => Task.Run(() => this.EventLoopAsync(this._cts.Token));

        public void Dispose()
        {
            this._cts.Cancel();
            this._cts.Dispose();
        }

        // Schickt eine Anfrage und liefert "result" – oder null, wenn Installify
        // nicht läuft. Bei einer Fehlerantwort gibt es eine Ausnahme.
        public async Task<JsonElement?> RequestAsync(String method, TimeSpan timeout)
        {
            using var cts = CancellationTokenSource.CreateLinkedTokenSource(this._cts.Token);
            cts.CancelAfter(timeout);
            NamedPipeClientStream pipe;
            try
            {
                pipe = await ConnectAsync(cts.Token);
            }
            catch (Exception ex) when (ex is TimeoutException || ex is IOException || ex is OperationCanceledException)
            {
                return null;
            }

            using (pipe)
            {
                var id = Interlocked.Increment(ref this._nextId);
                using var reader = new StreamReader(pipe, Utf8, false, 4096, leaveOpen: true);
                using var writer = new StreamWriter(pipe, Utf8, 4096, leaveOpen: true) { AutoFlush = true, NewLine = "\n" };
                await writer.WriteLineAsync(JsonSerializer.Serialize(new { id, method }));

                while (true)
                {
                    var line = await reader.ReadLineAsync(cts.Token);
                    if (line == null)
                    {
                        throw new IOException("Installify hat die Verbindung geschlossen.");
                    }
                    using var doc = JsonDocument.Parse(line);
                    var root = doc.RootElement;
                    if (!root.TryGetProperty("id", out var answerId) || answerId.ValueKind != JsonValueKind.Number || answerId.GetInt32() != id)
                    {
                        continue;
                    }
                    if (root.TryGetProperty("ok", out var ok) && ok.GetBoolean())
                    {
                        return root.TryGetProperty("result", out var result) ? result.Clone() : default(JsonElement);
                    }
                    var error = root.TryGetProperty("error", out var e) ? e.GetString() : "Unbekannter Fehler";
                    throw new InvalidOperationException(error);
                }
            }
        }

        // Startet Installify mit einem Schalter wie "--install-updates". Läuft es schon,
        // reicht die Einzelinstanz-Sperre den Schalter an die laufende Instanz weiter.
        public static Boolean Launch(String flag)
        {
            var exe = Discovery.FindExe();
            if (exe == null)
            {
                PluginLog.Warning("Installify.exe nicht gefunden");
                return false;
            }
            try
            {
                Process.Start(new ProcessStartInfo(exe, flag) { UseShellExecute = false })?.Dispose();
                return true;
            }
            catch (Exception ex)
            {
                PluginLog.Error(ex, "Installify konnte nicht gestartet werden");
                return false;
            }
        }

        private static async Task<NamedPipeClientStream> ConnectAsync(CancellationToken token)
        {
            var pipe = new NamedPipeClientStream(".", Discovery.PipeName(), PipeDirection.InOut, PipeOptions.Asynchronous);
            try
            {
                await pipe.ConnectAsync((Int32)ConnectTimeout.TotalMilliseconds, token);
                return pipe;
            }
            catch
            {
                pipe.Dispose();
                throw;
            }
        }

        private async Task EventLoopAsync(CancellationToken token)
        {
            while (!token.IsCancellationRequested)
            {
                try
                {
                    using var pipe = await ConnectAsync(token);
                    using var reader = new StreamReader(pipe, Utf8, false, 4096, leaveOpen: true);
                    using var writer = new StreamWriter(pipe, Utf8, 4096, leaveOpen: true) { AutoFlush = true, NewLine = "\n" };
                    await writer.WriteLineAsync("{\"id\":\"subscribe\",\"method\":\"subscribe\"}");
                    this.SetConnected(true);

                    String line;
                    while ((line = await reader.ReadLineAsync(token)) != null)
                    {
                        using var doc = JsonDocument.Parse(line);
                        if (doc.RootElement.TryGetProperty("event", out _))
                        {
                            this.EventReceived?.Invoke(doc.RootElement.Clone());
                        }
                    }
                }
                catch (OperationCanceledException) when (token.IsCancellationRequested)
                {
                    return;
                }
                catch (Exception ex) when (ex is TimeoutException || ex is IOException || ex is JsonException || ex is OperationCanceledException)
                {
                    // Installify läuft nicht oder wurde beendet – später erneut versuchen.
                }
                catch (Exception ex)
                {
                    PluginLog.Error(ex, "Fehler in der Ereignis-Verbindung zu Installify");
                }

                this.SetConnected(false);
                try
                {
                    await Task.Delay(ReconnectDelay, token);
                }
                catch (OperationCanceledException)
                {
                    return;
                }
            }
        }

        private void SetConnected(Boolean connected)
        {
            if (this.IsConnected == connected)
            {
                return;
            }
            this.IsConnected = connected;
            this.ConnectionChanged?.Invoke(connected);
        }
    }

    // Findet Pipe-Name und Exe. Installify schreibt beides bei jedem Start nach
    // %LOCALAPPDATA%\de.noahbeck.installify\remote.json.
    internal static class Discovery
    {
        private static String DiscoveryFile =>
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "de.noahbeck.installify", "remote.json");

        public static String PipeName()
        {
            var fromFile = ReadField("pipe");
            if (!String.IsNullOrEmpty(fromFile))
            {
                return fromFile.Replace(@"\\.\pipe\", "", StringComparison.OrdinalIgnoreCase);
            }
            // Gleiche Regel wie appcore::remote::pipe_name.
            var sb = new StringBuilder("installify-");
            foreach (var c in Environment.UserName)
            {
                sb.Append(Char.IsAsciiLetterOrDigit(c) || c == '-' || c == '_' || c == '.' ? Char.ToLowerInvariant(c) : '_');
            }
            return sb.ToString();
        }

        public static String FindExe()
        {
            var fromFile = ReadField("exe");
            if (!String.IsNullOrEmpty(fromFile) && File.Exists(fromFile))
            {
                return fromFile;
            }
            // Standardpfade des NSIS-Installers (für den Benutzer bzw. für alle Benutzer).
            var candidates = new[]
            {
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Installify", "installify.exe"),
                Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "Installify", "installify.exe"),
            };
            return candidates.FirstOrDefault(File.Exists);
        }

        private static String ReadField(String name)
        {
            try
            {
                using var doc = JsonDocument.Parse(File.ReadAllText(DiscoveryFile));
                return doc.RootElement.TryGetProperty(name, out var v) ? v.GetString() : null;
            }
            catch
            {
                return null;
            }
        }
    }
}
