using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Json;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;

namespace PostFormateo;

internal sealed partial class DesktopWindow : Form
{
    private const string AssetOrigin = "https://post-formateo.local/";
    private const string Entry = AssetOrigin + "index.html";
    private static readonly JsonSerializerOptions WebJson = new(JsonSerializerDefaults.Web);
    private static readonly Dictionary<string, string> Assets = new()
    {
        ["index.html"] = "text/html; charset=utf-8",
        ["style.css"] = "text/css; charset=utf-8",
        ["app.js"] = "text/javascript; charset=utf-8",
        ["icons.js"] = "text/javascript; charset=utf-8"
    };
    private readonly WebView2 _web = new() { Dock = DockStyle.Fill, DefaultBackgroundColor = Color.FromArgb(12, 13, 17) };
    private readonly Label _fallback = new() { Dock = DockStyle.Fill, TextAlign = ContentAlignment.MiddleCenter, ForeColor = Color.White, Text = "Abriendo LapiFormateo…" };
    private readonly CancellationTokenSource _lifetime = new();
    private readonly Dictionary<string, BackupTarget> _customTargets = new(LocalFiles.Paths);
    private readonly StringBuilder _jobLog = new();
    private readonly string _logFile = Path.Combine(LocalFiles.State, "Actividad", $"{DateTime.Now:yyyyMMdd-HHmmss}-{Environment.ProcessId}.txt");
    private readonly int? _driverTab;
    private CancellationTokenSource? _job;
    private Task<Hardware>? _hardwareTask;
    private Hardware? _hardware;
    private AsusDriver[] _asus = [];
    private DriverUpdate[] _updates = [];
    private InstalledApp[] _installedApps = [];
    private DiskVolume[] _volumes = [];
    private Snapshot? _snapshot;
    private string? _snapshotRoot;

    internal DesktopWindow(int? driverTab)
    {
        _driverTab = driverTab;
        Text = "LapiFormateo";
        StartPosition = FormStartPosition.CenterScreen;
        Size = new Size(1280, 850);
        MinimumSize = new Size(820, 590);
        AutoScaleMode = AutoScaleMode.Dpi;
        Font = new Font("Segoe UI", 11);
        BackColor = _web.DefaultBackgroundColor;
        if (Environment.ProcessPath is string executable) Icon = Icon.ExtractAssociatedIcon(executable);
        Controls.Add(_fallback);
        Shown += async (_, _) => await Initialize();
        FormClosing += (_, e) =>
        {
            if (_job != null)
            {
                e.Cancel = true;
                Send(new { kind = "notice", message = "Hay una tarea en curso. Podés detener los pasos pendientes desde la barra de actividad." });
                return;
            }
            _lifetime.Cancel();
        };
        FormClosed += (_, _) => _lifetime.Dispose();
    }

    [DllImport("dwmapi.dll")]
    private static extern int DwmSetWindowAttribute(IntPtr window, int attribute, in int value, int size);

    private void SetNativeTheme(bool dark)
    {
        int value = dark ? 1 : 0;
        if (OperatingSystem.IsWindowsVersionAtLeast(10, 0, 17763))
            DwmSetWindowAttribute(Handle, 20, value, sizeof(int));
    }

    private async Task Initialize()
    {
        SetNativeTheme(true);
        try
        {
            _web.Visible = false;
            Controls.Add(_web);
            var environment = await CoreWebView2Environment.CreateAsync(userDataFolder: Path.Combine(LocalFiles.State, "Interfaz"));
            if (IsDisposed) return;
            await _web.EnsureCoreWebView2Async(environment);
            if (IsDisposed) return;
            var browser = _web.CoreWebView2;
            browser.Settings.AreHostObjectsAllowed = false;
            browser.Settings.AreDevToolsEnabled = false;
            browser.Settings.AreDefaultContextMenusEnabled = false;
            browser.Settings.AreDefaultScriptDialogsEnabled = false;
            browser.Settings.IsStatusBarEnabled = false;
            browser.Settings.IsGeneralAutofillEnabled = false;
            browser.Settings.IsPasswordAutosaveEnabled = false;
            browser.NewWindowRequested += (_, e) => e.Handled = true;
            browser.PermissionRequested += (_, e) => e.State = CoreWebView2PermissionState.Deny;
            browser.NavigationStarting += (_, e) => e.Cancel = !string.Equals(e.Uri, Entry, StringComparison.Ordinal);
            browser.FrameNavigationStarting += (_, e) => e.Cancel = true;
            browser.AddWebResourceRequestedFilter(AssetOrigin + "*", CoreWebView2WebResourceContext.All, CoreWebView2WebResourceRequestSourceKinds.All);
            browser.WebResourceRequested += (_, e) =>
            {
                string path = new Uri(e.Request.Uri).AbsolutePath.TrimStart('/');
                bool icon = path.StartsWith("icons/", StringComparison.Ordinal) && path.EndsWith(".png", StringComparison.Ordinal) &&
                    !path.AsSpan(6).Contains('/');
                if (!Assets.TryGetValue(path, out var type) && !icon)
                {
                    e.Response = environment.CreateWebResourceResponse(null, 404, "Not found", "");
                    return;
                }
                var stream = typeof(DesktopWindow).Assembly.GetManifestResourceStream("PostFormateo.ui." + path.Replace('/', '.'));
                if (stream == null)
                {
                    e.Response = environment.CreateWebResourceResponse(null, 404, "Not found", "");
                    return;
                }
                const string csp = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'none'; base-uri 'none'; frame-ancestors 'none'; form-action 'none'";
                e.Response = environment.CreateWebResourceResponse(stream, 200, "OK", $"Content-Type: {type ?? "image/png"}\r\nContent-Security-Policy: {csp}\r\nX-Content-Type-Options: nosniff\r\nCache-Control: no-store");
            };
            browser.WebMessageReceived += Receive;
            browser.NavigationCompleted += (_, e) =>
            {
                if (e.IsSuccess) { _fallback.Visible = false; _web.Visible = true; _web.BringToFront(); }
                else _fallback.Text = $"No se pudo abrir la interfaz local ({e.WebErrorStatus}).";
            };
            browser.Navigate(Entry);
        }
        catch (WebView2RuntimeNotFoundException)
        {
            _fallback.Text = "Falta Microsoft Edge WebView2 Runtime.\nInstalalo para abrir LapiFormateo.";
            var get = new LinkLabel { Text = "Descargar WebView2", AutoSize = true, LinkColor = Color.LightSkyBlue, Dock = DockStyle.Bottom, Padding = new Padding(18) };
            get.LinkClicked += (_, _) => Commands.Open("https://developer.microsoft.com/microsoft-edge/webview2/");
            Controls.Add(get);
            get.BringToFront();
        }
        catch (Exception ex)
        {
            if (!IsDisposed) _fallback.Text = "No se pudo abrir LapiFormateo.\n" + ex.Message;
        }
    }

    private async void Receive(object? sender, CoreWebView2WebMessageReceivedEventArgs e)
    {
        if (!string.Equals(e.Source, Entry, StringComparison.Ordinal)) return;
        int id = 0;
        try
        {
            using var request = JsonDocument.Parse(e.WebMessageAsJson);
            var message = request.RootElement;
            id = message.GetProperty("id").GetInt32();
            // Native file pickers must run outside of WebView2's message event.
            await Task.Yield();
            var result = await Dispatch(message.GetProperty("action").GetString(), message.GetProperty("data"));
            Send(new { kind = "reply", id, result });
        }
        catch (OperationCanceledException) { Send(new { kind = "reply", id, canceled = true }); }
        catch (Exception ex) { Send(new { kind = "reply", id, error = ex.Message }); }
    }

    private void Send(object message)
    {
        if (IsDisposed || Disposing || _web.CoreWebView2 == null) return;
        if (InvokeRequired) { BeginInvoke(() => Send(message)); return; }
        if (string.Equals(_web.CoreWebView2.Source, Entry, StringComparison.Ordinal))
            _web.CoreWebView2.PostWebMessageAsJson(JsonSerializer.Serialize(message, WebJson));
    }

    private void Log(string message)
    {
        if (string.IsNullOrWhiteSpace(message)) return;
        if (InvokeRequired) { Invoke(() => Log(message)); return; }
        var line = $"[{DateTime.Now:HH:mm:ss}] {message.Trim()}";
        _jobLog.AppendLine(line);
        Send(new { kind = "log", message = line });
    }

    private async Task<object?> Job(string title, Func<CancellationToken, Task<object?>> work)
    {
        if (_job != null) throw new InvalidOperationException("Ya hay una tarea en curso.");
        using var cancel = CancellationTokenSource.CreateLinkedTokenSource(_lifetime.Token);
        _job = cancel;
        Send(new { kind = "job", title });
        Log(title);
        try
        {
            var result = await Task.Run(() => work(cancel.Token));
            Send(new { kind = "jobDone", title, canceled = cancel.IsCancellationRequested });
            return result;
        }
        catch (Exception ex)
        {
            Log(ex is OperationCanceledException ? "Se detuvieron los pasos pendientes." : ex.Message);
            Send(new { kind = "jobDone", title, canceled = ex is OperationCanceledException, error = ex is not OperationCanceledException });
            throw;
        }
        finally
        {
            _job = null;
            try
            {
                LocalFiles.PrepareDirectory(Path.GetDirectoryName(_logFile)!);
                LocalFiles.CheckPath(_logFile);
                File.AppendAllText(_logFile, _jobLog.ToString(), Encoding.UTF8);
                _jobLog.Clear();
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            { Send(new { kind = "log", message = "No se pudo guardar el registro: " + ex.Message }); }
        }
    }

    private string? ChooseFolder(string title, string? initial = null)
    {
        using var dialog = new FolderBrowserDialog { Description = title, UseDescriptionForTitle = true };
        if (Directory.Exists(initial)) dialog.SelectedPath = initial;
        return dialog.ShowDialog(this) == DialogResult.OK ? dialog.SelectedPath : null;
    }

    private string? ChooseFile(string title, string filter = "Todos los archivos|*.*")
    {
        using var dialog = new OpenFileDialog { Title = title, Filter = filter, CheckFileExists = true };
        return dialog.ShowDialog(this) == DialogResult.OK ? dialog.FileName : null;
    }

    private static string? Value(JsonElement input, string name) =>
        input.TryGetProperty(name, out var value) && value.ValueKind == JsonValueKind.String ? value.GetString() : null;
    private static bool Flag(JsonElement input, string name) =>
        input.TryGetProperty(name, out var value) && value.ValueKind == JsonValueKind.True;
    private static string Required(JsonElement input, string name) =>
        Value(input, name) is string value && !string.IsNullOrWhiteSpace(value) ? value : throw new IOException("Falta un valor requerido.");
    private static string PathValue(JsonElement input, string name = "path") => LocalFiles.Full(Required(input, name));
    private static T[] Selected<T>(JsonElement input, IEnumerable<T> available, Func<T, string> id)
    {
        var keys = input.GetProperty("ids").EnumerateArray().Select(item => item.GetString()).ToHashSet(LocalFiles.Paths);
        var selected = available.Where(item => keys.Contains(id(item))).ToArray();
        return selected.Length > 0 ? selected : throw new IOException("Marcá al menos un elemento.");
    }

    private void Elevate(int tab)
    {
        if (_job != null) throw new IOException("Esperá a que termine la tarea en curso.");
        var start = new ProcessStartInfo(Environment.ProcessPath!) { UseShellExecute = true, Verb = "runas" };
        start.ArgumentList.Add("--drivers");
        start.ArgumentList.Add(tab.ToString());
        using var child = Process.Start(start);
        if (child != null) Close();
    }
}
