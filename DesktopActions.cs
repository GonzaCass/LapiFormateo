using System.Diagnostics;
using System.Text.Json;

namespace PostFormateo;

internal sealed partial class DesktopWindow
{
    private static readonly string Recent = Path.Combine(LocalFiles.State, "ultimo-respaldo.json");
    private static readonly Dictionary<string, string[]> AppProcesses = new(LocalFiles.Paths)
    {
        ["lmstudio"] = ["LM Studio"], ["lmstudio-legacy"] = ["LM Studio"], ["lmstudio-presets"] = ["LM Studio"],
        ["jan-roaming"] = ["Jan"], ["jan-user"] = ["Jan"], ["gpt4all"] = ["chat", "gpt4all"], ["gpt4all-settings"] = ["chat", "gpt4all"],
        ["chatbox"] = ["Chatbox"], ["anythingllm"] = ["AnythingLLM"], ["codex"] = ["codex", "ChatGPT"],
        ["claude"] = ["claude"], ["claude-settings"] = ["claude"], ["claude-desktop"] = ["Claude"],
        ["chrome"] = ["chrome"], ["edge"] = ["msedge"], ["brave"] = ["brave"], ["vivaldi"] = ["vivaldi"],
        ["firefox"] = ["firefox"], ["hyperhdr"] = ["HyperHDR"], ["hyperhdr-legacy"] = ["HyperHDR"],
        ["notepadpp"] = ["notepad++"], ["mremoteng"] = ["mRemoteNG"], ["vlc"] = ["vlc"], ["mobaxterm"] = ["MobaXterm"],
        ["mobaxterm-docs"] = ["MobaXterm"], ["obsidian"] = ["Obsidian"], ["vscode"] = ["Code"], ["antigravity"] = ["Antigravity"],
        ["obs"] = ["obs64", "obs32"], ["streamlabs"] = ["Streamlabs Desktop", "Streamlabs OBS"],
        ["bambustudio"] = ["bambu-studio"], ["orcaslicer"] = ["orca-slicer"], ["cura"] = ["UltiMaker-Cura", "Cura"],
        ["prusaslicer"] = ["prusa-slicer"], ["flstudio"] = ["FL64", "FL"], ["ableton"] = ["Ableton Live 12 Suite", "Ableton Live 11 Suite"],
        ["reaper"] = ["reaper"], ["audacity"] = ["Audacity"], ["clonehero-docs"] = ["Clone Hero"], ["clonehero-local"] = ["Clone Hero"],
        ["osu"] = ["osu!"], ["osu-lazer"] = ["osu!"],
        ["hyte-nexus"] = ["HYTE Nexus", "Nexus"], ["logitech-ghub"] = ["lghub", "lghub_agent"],
        ["logi-options"] = ["logioptionsplus", "logioptionsplus_agent"], ["corsair-icue5"] = ["iCUE"], ["corsair-icue4"] = ["iCUE"],
        ["razer-synapse"] = ["Razer Synapse 3", "RazerAppEngine"], ["hyperx-ngenuity"] = ["NGenuity2Helper"],
        ["steelseries-gg"] = ["SteelSeriesGG", "SteelSeriesSonar"], ["elgato-streamdeck"] = ["StreamDeck"],
        ["elgato-wavelink"] = ["WaveLink"], ["nvidia-broadcast"] = ["NVIDIA Broadcast"], ["fxsound"] = ["FxSound"]
    };

    private object LocalInventory()
    {
        var processes = Running();
        return new
        {
            backup = Backup.Catalog().Concat(_customTargets.Values).Select(target => new
            {
                target.Id, target.Label, target.Group, target.Path, target.Custom,
                present = File.Exists(target.Path) || Directory.Exists(target.Path),
                running = AppsUsing([target.Id], processes)
            }).ToArray(),
            folders = UserFolders.Definitions.Select(folder =>
            {
                var current = UserFolders.Resolve(folder.Id);
                return new { folder.Key, folder.Label, folder.Subfolder, current, cloud = UserFolders.UsesOneDrive(current) };
            }).ToArray(),
            tweaks = WindowsSetup.Tweaks.Select(tweak => new { id = tweak.Name, tweak.Label, tweak.Description, active = WindowsSetup.Current(tweak) == tweak.Value }).ToArray(),
            debloat = Debloat.CatalogStatus(),
            inbox = WindowsSetup.Apps.Select(app => new { id = app.Package, app.Label }).ToArray(),
            apps = Downloads.Catalog.Select(app => new { app.Id, app.Name, app.Group, source = app.Source.ToString(), app.Portable }).ToArray(),
            runtimes = Maintenance.Runtimes,
            windowsVersions = UsbMedia.WindowsVersions,
            linuxDistros = UsbMedia.LinuxDistros,
            winget = Downloads.WinGet != null,
            admin = WindowsSetup.IsAdmin,
            driverTab = _driverTab
        };
    }

    private async Task<object> HardwareInventory(CancellationToken token)
    {
        if (_hardwareTask?.IsCompleted == true) _hardwareTask = null;
        var hardware = ReadHardware(token);
        var system = Discovery.SystemDetails(token);
        await Task.WhenAll(hardware, system);
        _hardware = await hardware;
        var details = await system;
        _volumes = Discovery.Volumes(details.Partitions);
        var suggested = Discovery.SuggestedBackup(_volumes);
        return new
        {
            _hardware.Board, _hardware.Build, _hardware.Manufacturer, _hardware.Revision,
            details.Os, details.Cpu, details.Gpus, details.Memory,
            asusSupported = Drivers.AsusSupported(_hardware),
            volumes = _volumes,
            suggestedBackup = suggested,
            recent = FindRecent(suggested)
        };
    }

    private Task<Hardware> ReadHardware(CancellationToken token)
    {
        if (_hardwareTask == null || _hardwareTask.IsFaulted || _hardwareTask.IsCanceled) _hardwareTask = Drivers.Detect(token);
        return _hardwareTask;
    }

    private static string AsusId(AsusDriver driver) => driver.Category + "/" + driver.Asset.Name;

    private string? FindRecent(string? suggested)
    {
        var roots = new HashSet<string>(LocalFiles.Paths);
        if (File.Exists(Recent))
        {
            try { roots.Add(LocalFiles.ReadJson<string>(Recent)); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or JsonException) { }
        }
        var bases = _volumes.SelectMany(disk => new[] { disk.Root, Path.Combine(disk.Root, "PostFormateo", "Respaldos") }).ToList();
        var programFolder = Path.GetDirectoryName(Environment.ProcessPath);
        if (programFolder != null) bases.Add(programFolder);
        if (suggested != null) bases.Add(suggested);
        foreach (var folder in bases.Distinct(LocalFiles.Paths))
        {
            try
            {
                if (!Directory.Exists(folder)) continue;
                LocalFiles.CheckPath(folder);
                roots.Add(folder);
                foreach (var child in Directory.EnumerateDirectories(folder, "PostFormateo-*")) roots.Add(child);
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { }
        }
        var possible = roots.Select(root => Path.Combine(root, Backup.Manifest)).Where(File.Exists)
            .OrderByDescending(File.GetLastWriteTimeUtc).ToArray();
        foreach (var path in possible)
        {
            try { LocalFiles.CheckPath(path); return path; }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { }
        }
        return null;
    }

    private static HashSet<string> Running()
    {
        var running = new HashSet<string>(LocalFiles.Paths);
        foreach (var process in Process.GetProcesses())
        {
            using (process)
                try { running.Add(process.ProcessName); }
                catch (InvalidOperationException) { }
        }
        return running;
    }

    private static string[] AppsUsing(IEnumerable<string> ids, HashSet<string> processes) => ids
        .Where(AppProcesses.ContainsKey).SelectMany(id => AppProcesses[id]).Where(processes.Contains).Distinct(LocalFiles.Paths).Order().ToArray();

    private static void RequireClosed(IEnumerable<string> ids)
    {
        var apps = AppsUsing(ids, Running());
        if (apps.Length > 0) throw new IOException("Cerrá estas aplicaciones antes de continuar: " + string.Join(", ", apps));
    }

    private object LoadSnapshot(string manifest)
    {
        manifest = LocalFiles.Full(manifest);
        if (!LocalFiles.Paths.Equals(Path.GetFileName(manifest), Backup.Manifest)) throw new IOException("Elegí el archivo respaldo.json.");
        var path = Path.GetDirectoryName(manifest)!;
        var snapshot = Backup.Read(path);
        var current = Backup.Catalog().ToDictionary(t => t.Id, LocalFiles.Paths);
        _snapshotRoot = path;
        _snapshot = snapshot;
        var counts = snapshot.Files.GroupBy(file => file.Target, LocalFiles.Paths).ToDictionary(group => group.Key, group => group.Count(), LocalFiles.Paths);
        return new
        {
            root = path, snapshot.Created, files = snapshot.Files.Count, issues = snapshot.Issues.Count,
            targets = snapshot.Targets.Select(target => new
            {
                target.Id, target.Group, target.Label, target.Directory,
                path = Backup.RestoreDestination(target, current),
                count = counts.GetValueOrDefault(target.Id)
            }).ToArray()
        };
    }

    private async Task<object?> Dispatch(string? action, JsonElement input)
    {
        var token = _lifetime.Token;
        switch (action)
        {
            case "local": return LocalInventory();
            case "hardware": return await HardwareInventory(token);
            case "versions": return await Discovery.Apps(token);
            case "inbox": return await WindowsSetup.InstalledInboxApps(token);
            case "asus":
                _hardware = await ReadHardware(token);
                _asus = Drivers.AsusSupported(_hardware) ? await Drivers.Asus(_hardware, token) : [];
                return _asus.Select(driver => new { id = AsusId(driver), driver.Category, driver.Name, driver.Date, driver.Match, driver.Asset.Version }).ToArray();
            case "updates":
                _updates = await Drivers.Scan(token);
                return _updates;
            case "cancel": _job?.Cancel(); return null;
            case "theme": SetNativeTheme(Flag(input, "dark")); return null;
            case "copy": Clipboard.SetText(Required(input, "text")); return null;
            case "chooseFolder": return ChooseFolder("Elegí una carpeta", Value(input, "initial"));
            case "add":
                var added = Flag(input, "directory") ? ChooseFolder("Carpeta adicional para respaldar") : ChooseFile("Archivo adicional para respaldar");
                if (added == null) return null;
                var existing = Backup.Catalog().Concat(_customTargets.Values).FirstOrDefault(target => LocalFiles.Paths.Equals(target.Path, added));
                if (existing == null)
                {
                    existing = new("custom-" + Guid.NewGuid().ToString("N"), "Personalizado", Path.GetFileName(Path.TrimEndingDirectorySeparator(added)), added, Custom: true);
                    _customTargets.Add(existing.Id, existing);
                }
                return new { existing.Id, existing.Label, existing.Group, existing.Path, existing.Custom, present = true, running = Array.Empty<string>() };
            case "diskCheck": return await WindowsSetup.SharesWindowsDisk(PathValue(input), token);
            case "backup":
                var destination = PathValue(input);
                var sources = Selected(input, Backup.Catalog().Concat(_customTargets.Values), target => target.Id);
                var allow = Flag(input, "allowSameDisk");
                return await Job("Creando respaldo", async ct =>
                {
                    RequireClosed(sources.Select(t => t.Id));
                    if (!allow && await WindowsSetup.SharesWindowsDisk(destination, ct) == true)
                        throw new IOException("El destino está en el disco físico de Windows.");
                    var path = Backup.Create(destination, sources, Log, ct);
                    try { LocalFiles.WriteJson(Recent, path); }
                    catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { Log("No se pudo recordar el destino: " + ex.Message); }
                    return new { root = path, manifest = Path.Combine(path, Backup.Manifest), issues = Backup.Read(path).Issues.Count };
                });
            case "openSnapshot":
                var manifest = ChooseFile("Abrí respaldo.json", "Respaldo de Post Formateo|respaldo.json");
                return manifest == null ? null : LoadSnapshot(manifest);
            case "loadSnapshot":
                return LoadSnapshot(PathValue(input));
            case "restorePath":
                var saved = _snapshot?.Targets.SingleOrDefault(t => LocalFiles.Paths.Equals(t.Id, Required(input, "id"))) ??
                    throw new IOException("El respaldo no está abierto.");
                if (saved.Directory) return ChooseFolder("Destino de " + saved.Label, Value(input, "initial"));
                using (var dialog = new SaveFileDialog { Title = "Destino de " + saved.Label, FileName = Path.GetFileName(saved.OriginalPath), OverwritePrompt = false, AddExtension = false })
                    return dialog.ShowDialog(this) == DialogResult.OK ? dialog.FileName : null;
            case "verify":
            case "restore":
                var snapshot = _snapshot ?? throw new IOException("Abrí un respaldo primero.");
                var root = _snapshotRoot!;
                if (action == "verify") return await Job("Verificando respaldo", ct =>
                    Task.FromResult<object?>(new { issues = Backup.Verify(root, snapshot, snapshot.Targets.Select(t => t.Id).ToHashSet(LocalFiles.Paths), Log, ct) }));
                var restore = Selected(input, snapshot.Targets, target => target.Id);
                var requested = input.GetProperty("paths");
                var paths = restore.ToDictionary(target => target.Id, target => PathValue(requested, target.Id), LocalFiles.Paths);
                var replace = Flag(input, "replace");
                return await Job("Restaurando respaldo", ct =>
                {
                    RequireClosed(paths.Keys);
                    return Task.FromResult<object?>(new { issues = Backup.Restore(root, snapshot, paths, replace, Log, ct) });
                });
            case "move":
            case "undoFolders":
                var folders = Selected(input, UserFolders.Definitions, folder => folder.Key);
                bool undo = action == "undoFolders";
                string targetFolder = undo ? "" : PathValue(input);
                return await Job(undo ? "Revirtiendo ubicaciones" : "Cambiando ubicaciones", ct =>
                    Task.FromResult<object?>(new { issues = undo ? UserFolders.Undo(folders, Log, ct) : UserFolders.Move(folders, targetFolder, Log, ct) }));
            case "packages":
                var packages = Selected(input, Downloads.Catalog, app => app.Id);
                var install = Flag(input, "install");
                var packageFolder = install ? null : PathValue(input);
                return await Job(install ? "Instalando programas" : "Descargando instaladores", async ct =>
                    new { issues = await Downloads.Packages(packages, packageFolder, install, Log, ct) });
            case "downloadAsus":
                var drivers = Selected(input, _asus, AsusId);
                var archive = PathValue(input);
                return await Job("Descargando controladores de ASUS", async ct => new { issues = await Drivers.DownloadAsus(drivers, archive, Log, ct) });
            case "applyUpdates":
                var updates = Selected(input, _updates, update => update.Id);
                var apply = Flag(input, "install");
                return await Job(apply ? "Instalando controladores" : "Descargando controladores", async ct => new { issues = await Drivers.ApplyUpdate(updates, apply, Log, ct) });
            case "exportDrivers":
                var exportPath = PathValue(input);
                return await Job("Exportando controladores", async ct => new { path = await Drivers.Export(exportPath, Log, ct) });
            case "importDrivers":
                var importPath = PathValue(input);
                return await Job("Instalando controladores de la copia", async ct => new { issues = await Drivers.Import(importPath, Log, ct) });
            case "removeApps":
                var apps = Selected(input, WindowsSetup.Apps, app => app.Package);
                return await Job("Quitando aplicaciones opcionales", async ct => new { issues = await WindowsSetup.RemoveApps(apps, Log, ct) });
            case "tweaks":
                var options = Selected(input, WindowsSetup.Tweaks, tweak => tweak.Name);
                bool revert = Flag(input, "undo");
                return await Job(revert ? "Revirtiendo ajustes" : "Aplicando ajustes", ct =>
                    Task.FromResult<object?>(new { issues = WindowsSetup.ChangeTweaks(options, revert, Log, ct) }));
            case "debloat":
                var rules = Selected(input, Debloat.Rules, rule => rule.Id);
                bool undoDebloat = Flag(input, "undo");
                return await Job(undoDebloat ? "Revirtiendo debloat" : "Aplicando debloat y optimización", async ct =>
                    new { issues = await Debloat.Run(rules, undoDebloat, Log, ct) });
            case "restorePoint":
                return await Job("Creando punto de restauración", async ct =>
                    new { message = await Debloat.CreateRestorePoint(Log, ct) });
            case "usbDrives":
                return await UsbMedia.ListDrives(token);
            case "chooseIso":
                var isoFile = ChooseFile("Elegí la imagen ISO oficial de Windows", "Imagen ISO|*.iso");
                return isoFile == null ? null : await UsbMedia.InspectIso(isoFile, token);
            case "exportUnattend":
                var outFolder = PathValue(input);
                var exportOpts = ParseUnattend(input);
                return await Job("Generando autounattend.xml y scripts de debloat", ct =>
                    Task.FromResult<object?>(new { path = UsbMedia.ExportUnattend(outFolder, exportOpts, Log), issues = 0 }));
            case "createUsb":
                int diskNumber = input.GetProperty("diskNumber").GetInt32();
                var isoPath = PathValue(input, "isoPath");
                var usbOpts = ParseUnattend(input);
                return await Job("Preparando USB booteable con Windows", async ct =>
                    new { path = await UsbMedia.CreateBootableUsb(diskNumber, isoPath, usbOpts, Log, ct), issues = 0 });
            case "chooseLinuxImage":
                var imgFile = ChooseFile("Elegí la imagen ISO o IMG (Linux / Batocera / Recalbox)", "Imágenes booteables|*.iso;*.img;*.gz|Todos los archivos|*.*");
                return imgFile == null ? null : UsbMedia.InspectLinuxImage(imgFile);
            case "flashLinuxUsb":
                int linuxDisk = input.GetProperty("diskNumber").GetInt32();
                var linuxImgPath = PathValue(input, "imagePath");
                return await Job("Grabando imagen Linux / Retro en USB", async ct =>
                    new { drive = await UsbMedia.FlashRawUsb(linuxDisk, linuxImgPath, Log, ct), issues = 0 });
            case "installedApps":
                _installedApps = await Task.Run(Maintenance.ListInstalledApps, token);
                return _installedApps.Select(a => new { a.Id, a.Name, a.Publisher, a.Version, a.InstallDate }).ToArray();
            case "installRuntimes":
                var runtimes = Selected(input, Maintenance.Runtimes, r => r.Id);
                return await Job("Instalando librerías y redistributables", async ct =>
                    new { issues = await Maintenance.InstallRuntimes(runtimes, Log, ct) });
            case "enableNetFx3":
                return await Job("Habilitando .NET Framework 3.5", async ct =>
                    new { message = await Maintenance.EnableNetFx3(Log, ct), issues = 0 });
            case "uninstallApp":
                var appId = Required(input, "id");
                var appToRemove = _installedApps.FirstOrDefault(a => LocalFiles.Paths.Equals(a.Id, appId))
                    ?? throw new IOException("El programa ya no está en la lista. Actualizá el listado.");
                return await Job("Desinstalando " + appToRemove.Name, async ct =>
                    new { message = await Maintenance.UninstallApp(appToRemove, Log, ct), issues = 0 });
            case "cleanTemp":
                return await Job("Limpiando archivos temporales y caché de shaders", ct =>
                {
                    var (files, bytes) = Maintenance.CleanTempFiles(Log, ct);
                    return Task.FromResult<object?>(new { files, mb = Math.Round(bytes / (1024.0 * 1024.0), 1), issues = 0 });
                });
            case "elevate":
                Elevate(input.GetProperty("tab").GetInt32());
                return null;
            case "openPath":
                var open = PathValue(input);
                if (!Directory.Exists(open)) throw new IOException("Esa carpeta todavía no existe.");
                Commands.Open(open);
                return null;
            case "open":
                OpenLink(Required(input, "link"), Value(input, "id"), Value(input, "arch"));
                return null;
            default: throw new IOException("Acción desconocida.");
        }
    }

    private static UnattendOptions ParseUnattend(JsonElement input)
    {
        var pkgs = input.TryGetProperty("bloatPackages", out var arr) && arr.ValueKind == JsonValueKind.Array
            ? arr.EnumerateArray().Select(e => e.GetString()).OfType<string>().ToArray()
            : UsbMedia.DefaultBloatPackages;
        return new(
            BypassRequirements: Flag(input, "bypassRequirements"),
            BypassMicrosoftAccount: Flag(input, "bypassMicrosoftAccount"),
            SkipPrivacy: Flag(input, "skipPrivacy"),
            DisableTelemetry: Flag(input, "disableTelemetry"),
            DisableAiBloat: Flag(input, "disableAiBloat"),
            RemoveBloatApps: Flag(input, "removeBloatApps"),
            GamingPerformance: Flag(input, "gamingPerformance"),
            ClassicExplorer: Flag(input, "classicExplorer"),
            CopyAppToUsb: Flag(input, "copyAppToUsb"),
            BloatPackages: pkgs,
            LocalUser: Value(input, "localUser"));
    }

    private void OpenLink(string link, string? id, string? arch = null)
    {
        string path = link switch
        {
            "vendor" => Downloads.Catalog.Single(app => app.Id == id).Page,
            "store" => "ms-windows-store://pdp/?ProductId=" + WindowsSetup.Apps.Single(app => app.Package == id).StoreId,
            "asus" => Drivers.AsusPage,
            "windowsUpdate" => "ms-settings:windowsupdate",
            "startup" => "ms-settings:startupapps",
            "storage" => "ms-settings:storagesense",
            "capture" => "ms-settings:gaming-gamedvr",
            "appInstaller" => "https://apps.microsoft.com/detail/9NBLGGH4NNS1",
            "windows11" => UsbMedia.Windows11DownloadPage,
            "winver" => UsbMedia.UrlForArch(UsbMedia.WindowsVersions.Single(w => w.Id == id), arch),
            "distro" => UsbMedia.LinuxDistros.Single(d => d.Id == id).Url,
            "portable" => Path.Combine(LocalFiles.State, "Portables"),
            "installers" => Path.Combine(LocalFiles.State, "Instaladores"),
            "logs" => Path.GetDirectoryName(_logFile)!,
            _ => throw new IOException("Destino desconocido.")
        };
        if (Path.IsPathFullyQualified(path) && !Directory.Exists(path)) throw new IOException("Esa carpeta todavía no existe.");
        Commands.Open(path);
    }
}
