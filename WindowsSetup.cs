using System.Runtime.InteropServices;
using System.Security.Principal;
using System.Text.Json;
using Microsoft.Win32;

namespace PostFormateo;

internal sealed record UserFolder(string Key, string Label, string Subfolder, Guid Id);
internal sealed record FolderChange(string Key, string Before, string After);

internal static class UserFolders
{
    internal static readonly UserFolder[] Definitions =
    [
        new("desktop", "Escritorio", "Escritorio", new("B4BFCC3A-DB2C-424C-B029-7FE99A87C641")),
        new("downloads", "Descargas", "Descargas", new("374DE290-123F-4565-9164-39C4925E467B")),
        new("documents", "Documentos", "Documentos", new("FDD39AD0-238F-46AF-ADB4-6C85480369C7")),
        new("pictures", "Imágenes", "Imágenes", new("33E28130-4E1E-4676-835A-98395C3BC3BB")),
        new("music", "Música", "Música", new("4BD8D571-6D19-48D3-BE97-422220080E43")),
        new("videos", "Vídeos", "Vídeos", new("18989B1D-99B5-455B-841C-AB7C74E4DDFC"))
    ];
    private static readonly string Journal = Path.Combine(LocalFiles.State, "carpetas.json");

    [DllImport("shell32.dll")]
    private static extern int SHGetKnownFolderPath(in Guid id, uint flags, IntPtr token, out IntPtr path);
    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    private static extern int SHSetKnownFolderPath(in Guid id, uint flags, IntPtr token, string path);
    [DllImport("shell32.dll")]
    private static extern void SHChangeNotify(int eventId, uint flags, IntPtr item1, IntPtr item2);

    internal static string Resolve(Guid folder)
    {
        var result = SHGetKnownFolderPath(folder, 0x4000, IntPtr.Zero, out var path);
        try
        {
            Marshal.ThrowExceptionForHR(result);
            return Marshal.PtrToStringUni(path) ?? throw new IOException("Windows no devolvió una ruta de usuario.");
        }
        finally { Marshal.FreeCoTaskMem(path); }
    }

    private static List<FolderChange> ReadJournal() => File.Exists(Journal) ? LocalFiles.ReadJson<List<FolderChange>>(Journal) : [];

    internal static string Destination(string baseDirectory, UserFolder folder)
    {
        var root = LocalFiles.Full(baseDirectory);
        var volume = Path.GetPathRoot(root)!;
        var systemVolume = Path.GetPathRoot(Environment.SystemDirectory);
        if (LocalFiles.Paths.Equals(volume, systemVolume) || new DriveInfo(volume).DriveType != DriveType.Fixed)
            throw new IOException("Elegí una carpeta de una unidad local fija distinta de la unidad de Windows.");
        return LocalFiles.Child(root, folder.Subfolder);
    }

    internal static int Move(IReadOnlyList<UserFolder> folders, string baseDirectory, Action<string> log, CancellationToken token)
    {
        var moves = folders.Select(folder => (Folder: folder, Before: LocalFiles.Full(Resolve(folder.Id)), After: Destination(baseDirectory, folder))).ToArray();
        var allPaths = Definitions.Select(folder => (folder.Key, Path: LocalFiles.Full(Resolve(folder.Id)))).ToArray();
        int failures = 0;
        var journal = ReadJournal();
        foreach (var move in moves)
        {
            token.ThrowIfCancellationRequested();
            try
            {
                if (LocalFiles.Paths.Equals(move.Before, move.After)) { log(move.Folder.Label + " ya apunta a ese destino."); continue; }
                if (LocalFiles.Inside(move.Before, move.After) || LocalFiles.Inside(move.After, move.Before) ||
                    allPaths.Any(current => current.Key != move.Folder.Key &&
                        (LocalFiles.Inside(current.Path, move.After) || LocalFiles.Inside(move.After, current.Path) ||
                         LocalFiles.Inside(current.Path, move.Before) || LocalFiles.Inside(move.Before, current.Path))))
                    throw new IOException("La ruta se superpone con otra carpeta de usuario.");
                if (Path.GetPathRoot(move.Before) == move.Before)
                    throw new IOException("La ubicación actual es la raíz de una unidad: " + move.Before);
                if (UsesOneDrive(move.Before) || UsesOneDrive(move.After))
                    throw new IOException("OneDrive administra esta ruta. Desactivá su copia de carpetas antes de cambiarla.");
                LocalFiles.CheckPath(move.Before);
                LocalFiles.PrepareDirectory(move.After);
                var errors = new List<string>();
                if (Directory.Exists(move.Before))
                    foreach (var item in LocalFiles.Walk(move.Before, (_, _) => true, errors.Add, token))
                    {
                        var to = LocalFiles.Child(move.After, Path.GetRelativePath(move.Before, item));
                        if (Directory.Exists(item)) LocalFiles.PrepareDirectory(to);
                        else if (File.Exists(to))
                        {
                            LocalFiles.CheckPath(to);
                            if (!LocalFiles.Paths.Equals(LocalFiles.Hash(item, token), LocalFiles.Hash(to, token)))
                                errors.Add("Conflicto entre " + item + " y " + to);
                        }
                        else LocalFiles.CopyVerified(item, to, token);
                    }
                foreach (var error in errors) log(error);
                if (errors.Count > 0) throw new IOException("Quedaron archivos sin copiar. Se conserva la ubicación anterior.");
                token.ThrowIfCancellationRequested();
                if (!journal.Any(item => item.Key == move.Folder.Key && LocalFiles.Paths.Equals(item.Before, move.Before) && LocalFiles.Paths.Equals(item.After, move.After)))
                {
                    journal.Add(new(move.Folder.Key, move.Before, move.After));
                    LocalFiles.WriteJson(Journal, journal);
                }
                Marshal.ThrowExceptionForHR(SHSetKnownFolderPath(move.Folder.Id, 0, IntPtr.Zero, move.After));
                log(move.Folder.Label + " → " + move.After);
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or COMException) { failures++; log(move.Folder.Label + " — " + ex.Message); }
        }
        SHChangeNotify(0x08000000, 0, IntPtr.Zero, IntPtr.Zero);
        return failures;
    }

    internal static bool UsesOneDrive(string location)
    {
        if (location.Split(Path.DirectorySeparatorChar).Any(part => part.Equals("OneDrive", StringComparison.OrdinalIgnoreCase) ||
            part.StartsWith("OneDrive - ", StringComparison.OrdinalIgnoreCase))) return true;
        var directories = new[] { "OneDrive", "OneDriveConsumer", "OneDriveCommercial" }.Select(Environment.GetEnvironmentVariable)
            .OfType<string>().Where(Path.IsPathFullyQualified);
        return directories.Any(path => LocalFiles.Inside(LocalFiles.Full(path), location));
    }

    internal static int Undo(IReadOnlyList<UserFolder> folders, Action<string> log, CancellationToken token)
    {
        var journal = ReadJournal();
        int failures = 0;
        foreach (var folder in folders)
        {
            token.ThrowIfCancellationRequested();
            try
            {
                var current = LocalFiles.Full(Resolve(folder.Id));
                var change = journal.LastOrDefault(item => item.Key == folder.Key && LocalFiles.Paths.Equals(item.After, current));
                if (change is null) { log(folder.Label + " · sin cambio registrado para esta ubicación."); continue; }
                if (UsesOneDrive(current) || UsesOneDrive(change.Before) || Definitions.Where(item => item != folder).Any(item =>
                    LocalFiles.Inside(LocalFiles.Full(Resolve(item.Id)), change.Before) || LocalFiles.Inside(change.Before, LocalFiles.Full(Resolve(item.Id)))))
                    throw new IOException("La ubicación anterior ahora está administrada por OneDrive o se superpone con otra carpeta de usuario.");
                LocalFiles.PrepareDirectory(change.Before);
                Marshal.ThrowExceptionForHR(SHSetKnownFolderPath(folder.Id, 0, IntPtr.Zero, change.Before));
                journal.Remove(change);
                LocalFiles.WriteJson(Journal, journal);
                log(folder.Label + " → " + change.Before + " · los archivos de " + current + " siguen ahí.");
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or COMException) { failures++; log(folder.Label + " — " + ex.Message); }
        }
        SHChangeNotify(0x08000000, 0, IntPtr.Zero, IntPtr.Zero);
        return failures;
    }
}

internal sealed record InboxApp(string Label, string Package, string StoreId);
internal sealed record WindowsTweak(string Label, string Description, string Key, string Name, int Value);
internal sealed record PreviousValue(string Name, int? Value);

internal static class WindowsSetup
{
    internal static bool IsAdmin => new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator);

    internal static async Task<bool?> SharesWindowsDisk(string destination, CancellationToken token)
    {
        var windows = Path.GetPathRoot(Environment.SystemDirectory);
        var other = Path.GetPathRoot(LocalFiles.Full(destination));
        if (LocalFiles.Paths.Equals(windows, other)) return true;
        if (windows is not { Length: 3 } || other is not { Length: 3 }) return null;
        var result = await Commands.PowerShell("""
            $a=@(Get-Partition -DriveLetter $env:POSTFORMATEO_SYSTEM | Select-Object -ExpandProperty DiskNumber)
            $b=@(Get-Partition -DriveLetter $env:POSTFORMATEO_DESTINATION | Select-Object -ExpandProperty DiskNumber)
            if($a.Count -eq 1 -and $b.Count -eq 1){$a[0] -eq $b[0]}
            """, token, new Dictionary<string, string> { ["POSTFORMATEO_SYSTEM"] = windows[..1], ["POSTFORMATEO_DESTINATION"] = other[..1] });
        return result.Code == 0 && bool.TryParse(result.Output, out bool sharesDisk) ? sharesDisk : null;
    }
    internal static readonly InboxApp[] Apps =
    [
        new("Clipchamp", "Clipchamp.Clipchamp", "9P1J8S7CCWWT"),
        new("Microsoft News", "Microsoft.BingNews", "9WZDNCRFHVFW"),
        new("Microsoft Weather", "Microsoft.BingWeather", "9WZDNCRFJ3Q2"),
        new("Colección de Solitario", "Microsoft.MicrosoftSolitaireCollection", "9WZDNCRFHWD2"),
        new("Centro de opiniones", "Microsoft.WindowsFeedbackHub", "9NBLGGH4R32N"),
        new("Microsoft To Do", "Microsoft.Todos", "9NBLGGH5R558"),
        new("Outlook nuevo", "Microsoft.OutlookForWindows", "9NRX63209R7B"),
        new("Xbox", "Microsoft.GamingApp", "9MV0B5HZVK9Z"),
        new("Xbox Game Bar", "Microsoft.XboxGamingOverlay", "9NZKPSTSNW4P"),
        new("Teléfono móvil / Enlace Móvil", "Microsoft.YourPhone", "9NMPJ99VJBWV"),
        new("Mapas de Windows", "Microsoft.WindowsMaps", "9WZDNCRDTBVB"),
        new("Grabadora de sonido", "Microsoft.WindowsSoundRecorder", "9WZDNCRFHWKN"),
        new("Microsoft Copilot", "Microsoft.Copilot", "9NHT9RB2F4HD"),
        new("Microsoft Teams", "MSTeams", "XP8BT8DW290MPQ"),
        new("Microsoft 365 (Office Hub)", "Microsoft.MicrosoftOfficeHub", "9WZDNCRD29V9"),
        new("Obtener ayuda (Get Help)", "Microsoft.GetHelp", "9PKDZBMV1H3T"),
        new("Sugerencias (Get Started)", "Microsoft.Getstarted", "9WZDNCRFHV4N"),
        new("Asistencia rápida", "MicrosoftCorporationII.QuickAssist", "9P7BP5VNWKX5"),
        new("Power Automate", "Microsoft.PowerAutomateDesktop", "9NFTCH6J7FHV"),
        new("Contactos (People)", "Microsoft.People", "9NBLGGH10PG8"),
        new("Películas y TV", "Microsoft.ZuneVideo", "9WZDNCRFJ3P2"),
        new("Notas rápidas (Sticky Notes)", "Microsoft.MicrosoftStickyNotes", "9NBLGGH4QGHW"),
        new("Bing Search", "Microsoft.BingSearch", "9NZBF4GT040C"),
        new("Microsoft Family", "MicrosoftCorporationII.MicrosoftFamily", "9PDMP7099312")
    ];
    private const string Explorer = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    private const string Windows = @"Software\Microsoft\Windows\CurrentVersion\";
    internal static readonly WindowsTweak[] Tweaks =
    [
        new("Mostrar extensiones de archivo", "Explorador · muestra sufijos como .zip o .exe.", Explorer, "HideFileExt", 0),
        new("Mostrar archivos ocultos", "Explorador · hace visibles los archivos ocultos normales.", Explorer, "Hidden", 1),
        new("Ocultar recomendaciones de sincronización", "Explorador · quita avisos de proveedores de sincronización.", Explorer, "ShowSyncProviderNotifications", 0),
        new("Quitar sugerencias de Windows", "Usuario actual · reduce notificaciones de consejos.", Windows + "ContentDeliveryManager", "SubscribedContent-338389Enabled", 0),
        new("Quitar la experiencia de bienvenida", "Usuario actual · reduce sugerencias después de actualizaciones.", Windows + "ContentDeliveryManager", "SubscribedContent-310093Enabled", 0),
        new("Desactivar captura en segundo plano", "Game DVR · desactiva la opción de grabar lo que ocurrió.", Windows + "GameDVR", "HistoricalCaptureEnabled", 0)
    ];
    private static readonly string TweakJournal = Path.Combine(LocalFiles.State, "ajustes.json");

    internal static async Task<HashSet<string>> InstalledInboxApps(CancellationToken token)
    {
        var json = Commands.Require(await Commands.PowerShell("ConvertTo-Json -InputObject @(Get-AppxPackage | ForEach-Object { $_.Name }) -Compress", token));
        return (JsonSerializer.Deserialize<string[]>(json) ?? []).ToHashSet(LocalFiles.Paths);
    }

    internal static async Task<int> RemoveApps(IEnumerable<InboxApp> apps, Action<string> log, CancellationToken token)
    {
        int errors = 0;
        foreach (var app in apps)
        {
            token.ThrowIfCancellationRequested();
            var result = await Commands.PowerShell("$items=@(Get-AppxPackage -Name $env:POSTFORMATEO_PACKAGE | Where-Object Name -eq $env:POSTFORMATEO_PACKAGE); foreach($item in $items){Remove-AppxPackage -Package $item.PackageFullName -ErrorAction Stop}; $items.Count", token,
                new Dictionary<string, string> { ["POSTFORMATEO_PACKAGE"] = app.Package });
            if (result.Code != 0) { errors++; log(app.Label + " — " + result.Details); }
            else log(app.Label + (result.Output == "0" ? " · no estaba instalada." : " · desinstalada del usuario actual."));
        }
        return errors;
    }

    internal static int? Current(WindowsTweak tweak)
    {
        using var key = Registry.CurrentUser.OpenSubKey(tweak.Key);
        return key?.GetValue(tweak.Name) as int?;
    }

    internal static int ChangeTweaks(IEnumerable<WindowsTweak> tweaks, bool undo, Action<string> log, CancellationToken token)
    {
        int errors = 0;
        var journal = File.Exists(TweakJournal) ? LocalFiles.ReadJson<List<PreviousValue>>(TweakJournal) : [];
        foreach (var tweak in tweaks)
        {
            token.ThrowIfCancellationRequested();
            var original = journal.FirstOrDefault(item => item.Name == tweak.Name);
            try
            {
                using var key = Registry.CurrentUser.CreateSubKey(tweak.Key);
                if (undo)
                {
                    if (original is null) { log(tweak.Label + " · sin cambio registrado."); continue; }
                    var current = key.GetValue(tweak.Name);
                    if (!Equals(current, original.Value))
                    {
                        if (!Equals(current, tweak.Value)) throw new IOException("Otro programa o Windows cambió este ajuste después de aplicarlo.");
                        if (original.Value is int numberBefore) key.SetValue(tweak.Name, numberBefore, RegistryValueKind.DWord);
                        else key.DeleteValue(tweak.Name, false);
                    }
                    journal.Remove(original);
                    LocalFiles.WriteJson(TweakJournal, journal);
                }
                else
                {
                    var current = key.GetValue(tweak.Name);
                    if (current is int number && number == tweak.Value) { log(tweak.Label + " · ya aplicado."); continue; }
                    if (current != null && current is not int) throw new IOException("El tipo de valor actual no es compatible.");
                    if (original is null)
                    {
                        journal.Add(new(tweak.Name, current as int?));
                        LocalFiles.WriteJson(TweakJournal, journal);
                    }
                    key.SetValue(tweak.Name, tweak.Value, RegistryValueKind.DWord);
                }
                log(tweak.Label + (undo ? " · restaurado." : " · aplicado."));
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or System.Security.SecurityException)
            { errors++; log(tweak.Label + " — " + ex.Message); }
        }
        log("Cerrá sesión y volvé a entrar para que el Explorador vuelva a cargar sus preferencias.");
        return errors;
    }
}
