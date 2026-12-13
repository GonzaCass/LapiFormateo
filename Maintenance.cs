using System.Diagnostics;
using System.Text.RegularExpressions;
using Microsoft.Win32;

namespace PostFormateo;

internal sealed record RuntimePackage(string Id, string Name, string Group, string Description, bool GamingPack);
internal sealed record InstalledApp(string Id, string Name, string Publisher, string Version, string InstallDate, string UninstallCommand, string? InstallLocation);

internal static class Maintenance
{
    internal static readonly RuntimePackage[] Runtimes =
    [
        // DirectX, Audio y Frameworks de juegos
        new("Microsoft.DirectX", "DirectX End-User Runtime (DX9 / DX10 / DX11)", "DirectX y juegos", "Librerías d3dx9 / xinput / xaudio necesarias para juegos clásicos y modernos.", true),
        new("Microsoft.XNARedist", "Microsoft XNA Framework 4.0", "DirectX y juegos", "Requerido por varios juegos indie y clásicos de Windows.", true),
        new("CreativeTechnology.OpenAL", "OpenAL 1.1 Audio Runtime", "DirectX y juegos", "Motor de audio 3D requerido por juegos clásicos y emuladores.", true),

        // Visual C++ Redistributables (2005 -> 2015-2022)
        new("Microsoft.VCRedist.2015+.x64", "Visual C++ 2015–2022 (x64)", "Visual C++ (64 bits)", "Redistributable actual de 64 bits (imprescindible para casi todos los juegos).", true),
        new("Microsoft.VCRedist.2015+.x86", "Visual C++ 2015–2022 (x86)", "Visual C++ (32 bits)", "Redistributable actual de 32 bits (juegos y launchers x86).", true),
        new("Microsoft.VCRedist.2013.x64", "Visual C++ 2013 (x64)", "Visual C++ (64 bits)", "Requerido por juegos y motores de 2013–2018.", true),
        new("Microsoft.VCRedist.2013.x86", "Visual C++ 2013 (x86)", "Visual C++ (32 bits)", "Versión 32 bits de Visual C++ 2013.", true),
        new("Microsoft.VCRedist.2012.x64", "Visual C++ 2012 (x64)", "Visual C++ (64 bits)", "Requerido por juegos de 2012–2016.", true),
        new("Microsoft.VCRedist.2012.x86", "Visual C++ 2012 (x86)", "Visual C++ (32 bits)", "Versión 32 bits de Visual C++ 2012.", true),
        new("Microsoft.VCRedist.2010.x64", "Visual C++ 2010 SP1 (x64)", "Visual C++ (64 bits)", "Requerido por títulos de 2010–2014.", true),
        new("Microsoft.VCRedist.2010.x86", "Visual C++ 2010 SP1 (x86)", "Visual C++ (32 bits)", "Versión 32 bits de Visual C++ 2010.", true),
        new("Microsoft.VCRedist.2008.x64", "Visual C++ 2008 SP1 (x64)", "Visual C++ (64 bits)", "Requerido por juegos antiguos de 2008–2011.", true),
        new("Microsoft.VCRedist.2008.x86", "Visual C++ 2008 SP1 (x86)", "Visual C++ (32 bits)", "Versión 32 bits de Visual C++ 2008.", true),
        new("Microsoft.VCRedist.2005.x64", "Visual C++ 2005 SP1 (x64)", "Visual C++ (64 bits)", "Requerido por juegos clásicos de 2005–2008.", true),
        new("Microsoft.VCRedist.2005.x86", "Visual C++ 2005 SP1 (x86)", "Visual C++ (32 bits)", "Versión 32 bits de Visual C++ 2005.", true),

        // .NET Desktop Runtimes
        new("Microsoft.DotNet.DesktopRuntime.9", ".NET 9 Desktop Runtime", ".NET Runtime", "Runtime moderno para aplicaciones de escritorio .NET 9.", false),
        new("Microsoft.DotNet.DesktopRuntime.8", ".NET 8 Desktop Runtime (LTS)", ".NET Runtime", "Versión LTS actual usada por herramientas modernas y mods.", true),
        new("Microsoft.DotNet.DesktopRuntime.6", ".NET 6 Desktop Runtime", ".NET Runtime", "Compatibilidad con aplicaciones y utilidades compiladas en .NET 6.", false)
    ];

    internal static async Task<int> InstallRuntimes(IEnumerable<RuntimePackage> packages, Action<string> log, CancellationToken token)
    {
        var winget = Downloads.WinGet ?? throw new IOException("Falta WinGet. Instalá o actualizá App Installer desde Microsoft Store.");
        int errors = 0;
        foreach (var pkg in packages)
        {
            token.ThrowIfCancellationRequested();
            log("Instalando " + pkg.Name + "…");
            try
            {
                string[] args = ["install", "--id", pkg.Id, "--exact", "--source", "winget",
                    "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"];
                var result = await Commands.Run(winget, args, token);
                if (result.Code == unchecked((int)0x8A15002B))
                    log(pkg.Name + " · ya está instalada la última versión.");
                else
                    log(Commands.Require(result));
            }
            catch (Exception ex) when (ex is not OperationCanceledException || !token.IsCancellationRequested)
            {
                errors++;
                log(pkg.Name + " — " + ex.Message);
            }
        }
        return errors;
    }

    internal static async Task<string> EnableNetFx3(Action<string> log, CancellationToken token)
    {
        if (!WindowsSetup.IsAdmin)
            throw new IOException("Habilitar .NET Framework 3.5 requiere permisos de administrador.");
        log("Habilitando .NET Framework 3.5 (característica oficial de Windows)…");
        var res = await Commands.Run(Commands.Tool("dism.exe"), ["/Online", "/Enable-Feature", "/FeatureName:NetFx3", "/All", "/NoRestart"], token);
        if (res.Code is 0 or 3010)
        {
            log(".NET Framework 3.5 habilitado correctamente.");
            return res.Code == 3010 ? "Habilitado (requiere reinicio)." : "Habilitado correctamente.";
        }
        throw new IOException($"DISM devolvió código {res.Code}. {res.Details}");
    }

    internal static InstalledApp[] ListInstalledApps()
    {
        var list = new List<InstalledApp>();
        var seen = new HashSet<string>(LocalFiles.Paths);
        const string subKeyPath = @"Software\Microsoft\Windows\CurrentVersion\Uninstall";

        foreach (var hive in new[] { RegistryHive.LocalMachine, RegistryHive.CurrentUser })
        {
            foreach (var view in new[] { RegistryView.Registry64, RegistryView.Registry32 })
            {
                try
                {
                    using var root = RegistryKey.OpenBaseKey(hive, view);
                    using var uninstall = root.OpenSubKey(subKeyPath);
                    if (uninstall == null) continue;
                    foreach (var keyName in uninstall.GetSubKeyNames())
                    {
                        using var app = uninstall.OpenSubKey(keyName);
                        if (app == null) continue;
                        if (app.GetValue("SystemComponent") is int sys && sys == 1) continue;
                        if (app.GetValue("ParentKeyName") != null) continue;
                        var name = (app.GetValue("DisplayName") as string)?.Trim();
                        var cmd = (app.GetValue("UninstallString") as string)?.Trim();
                        if (string.IsNullOrWhiteSpace(name) || string.IsNullOrWhiteSpace(cmd)) continue;

                        var publisher = (app.GetValue("Publisher") as string)?.Trim() ?? "";
                        var version = (app.GetValue("DisplayVersion") as string)?.Trim() ?? "";
                        var date = (app.GetValue("InstallDate") as string)?.Trim() ?? "";
                        var location = (app.GetValue("InstallLocation") as string)?.Trim();
                        var dedupKey = name + "|" + version;
                        if (!seen.Add(dedupKey)) continue;

                        var id = $"{hive}:{view}:{keyName}";
                        list.Add(new(id, name, publisher, version, FormatInstallDate(date), cmd, location));
                    }
                }
                catch { }
            }
        }
        return list.OrderBy(a => a.Name, StringComparer.OrdinalIgnoreCase).ToArray();
    }

    internal static async Task<string> UninstallApp(InstalledApp app, Action<string> log, CancellationToken token)
    {
        token.ThrowIfCancellationRequested();
        log("Iniciando desinstalador de " + app.Name + "…");
        var (file, args) = ParseUninstallCommand(app.UninstallCommand);
        var start = new ProcessStartInfo(file, args) { UseShellExecute = true };
        using var proc = Process.Start(start) ?? throw new IOException("No se pudo iniciar el desinstalador de " + app.Name);
        await proc.WaitForExitAsync(token);
        log($"{app.Name} · desinstalador finalizado (código {proc.ExitCode}).");
        return $"Desinstalador finalizado (código {proc.ExitCode}).";
    }

    internal static (int Files, long Bytes) CleanTempFiles(Action<string> log, CancellationToken token)
    {
        var dirs = new[]
        {
            Path.GetTempPath(),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "D3DSCache"),
            Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"NVIDIA\DXCache")
        };

        int deletedFiles = 0;
        long freedBytes = 0;
        foreach (var dir in dirs)
        {
            if (!Directory.Exists(dir)) continue;
            log("Limpiando temporales en " + dir);
            foreach (var file in SafeEnumerateFiles(dir))
            {
                token.ThrowIfCancellationRequested();
                try
                {
                    var fi = new FileInfo(file);
                    if (fi.Attributes.HasFlag(FileAttributes.ReparsePoint)) continue;
                    long len = fi.Length;
                    fi.Delete();
                    deletedFiles++;
                    freedBytes += len;
                }
                catch { }
            }
            foreach (var sub in SafeEnumerateDirectories(dir))
            {
                token.ThrowIfCancellationRequested();
                try
                {
                    var di = new DirectoryInfo(sub);
                    if (di.Attributes.HasFlag(FileAttributes.ReparsePoint)) continue;
                    if (!Directory.EnumerateFileSystemEntries(sub).Any()) di.Delete(false);
                }
                catch { }
            }
        }
        log($"Limpieza completada · {deletedFiles:N0} archivos eliminados · {freedBytes / (1024.0 * 1024.0):N1} MB liberados.");
        return (deletedFiles, freedBytes);
    }

    private static IEnumerable<string> SafeEnumerateFiles(string root)
    {
        var stack = new Stack<string>();
        stack.Push(root);
        while (stack.TryPop(out var dir))
        {
            string[] files;
            try { files = Directory.GetFiles(dir); } catch { continue; }
            foreach (var f in files) yield return f;
            string[] subs;
            try { subs = Directory.GetDirectories(dir); } catch { continue; }
            foreach (var s in subs)
            {
                try { if (!File.GetAttributes(s).HasFlag(FileAttributes.ReparsePoint)) stack.Push(s); }
                catch { }
            }
        }
    }

    private static IEnumerable<string> SafeEnumerateDirectories(string root)
    {
        try { return Directory.GetDirectories(root); }
        catch { return []; }
    }

    private static (string File, string Args) ParseUninstallCommand(string raw)
    {
        raw = raw.Trim();
        var msiMatch = Regex.Match(raw, @"msiexec(?:\.exe)?\s+(.+)", RegexOptions.IgnoreCase);
        if (msiMatch.Success)
        {
            var args = Regex.Replace(msiMatch.Groups[1].Value, @"/I\b", "/X", RegexOptions.IgnoreCase);
            return (Commands.Tool("msiexec.exe"), args);
        }
        if (raw.StartsWith('"'))
        {
            int end = raw.IndexOf('"', 1);
            if (end > 1) return (raw[1..end], raw[(end + 1)..].Trim());
        }
        int exeEnd = raw.IndexOf(".exe", StringComparison.OrdinalIgnoreCase);
        if (exeEnd > 0)
        {
            int split = exeEnd + 4;
            return (raw[..split].Trim(), raw[split..].Trim());
        }
        int space = raw.IndexOf(' ');
        return space > 0 ? (raw[..space], raw[(space + 1)..].Trim()) : (raw, "");
    }

    private static string FormatInstallDate(string raw)
    {
        if (raw.Length == 8 && int.TryParse(raw[..4], out int y) && int.TryParse(raw[4..6], out int m) && int.TryParse(raw[6..8], out int d))
            return $"{d:00}/{m:00}/{y:0000}";
        return raw;
    }
}
