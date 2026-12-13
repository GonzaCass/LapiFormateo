using System.Text.Json;
using System.Text.RegularExpressions;
using Microsoft.Win32;

namespace PostFormateo;

internal sealed record DiskVolume(string Root, string Label, long Free, long Size, int? Disk, bool? Separate);
internal sealed record SystemDetails(string Os, string Cpu, string[] Gpus, long Memory, Dictionary<string, int> Partitions);
internal sealed record AppVersion(string? Installed, string? Latest);

internal static class Discovery
{
    internal static async Task<SystemDetails> SystemDetails(CancellationToken token)
    {
        var result = await Commands.PowerShell("""
            $o=Get-CimInstance Win32_OperatingSystem
            $c=Get-CimInstance Win32_ComputerSystem
            $cpu=Get-CimInstance Win32_Processor | Select-Object -First 1
            $gpu=@(Get-CimInstance Win32_VideoController | Where-Object Name | Select-Object -ExpandProperty Name -Unique)
            $p=@{}
            Get-Partition -ErrorAction SilentlyContinue | Where-Object DriveLetter | ForEach-Object { $p[[string]$_.DriveLetter]=[int]$_.DiskNumber }
            $memory=(Get-CimInstance Win32_PhysicalMemory | Measure-Object Capacity -Sum).Sum
            if(!$memory){$memory=$c.TotalPhysicalMemory}
            @{Os=([string]$o.Caption -replace '^Microsoft ','');Cpu=([string]$cpu.Name).Trim();Gpus=$gpu;Memory=[long]$memory;Partitions=$p} |
                ConvertTo-Json -Compress -Depth 4
            """, token);
        return JsonSerializer.Deserialize<SystemDetails>(Commands.Require(result)) ?? throw new IOException("Windows no devolvió los datos del equipo.");
    }

    internal static DiskVolume[] Volumes(IReadOnlyDictionary<string, int> partitions)
    {
        var system = Path.GetPathRoot(Environment.SystemDirectory)!;
        int? systemDisk = partitions.TryGetValue(system[..1], out int number) ? number : null;
        var entries = new List<DiskVolume>();
        foreach (var drive in DriveInfo.GetDrives())
        {
            if (drive.DriveType is not (DriveType.Fixed or DriveType.Removable)) continue;
            try
            {
                if (!drive.IsReady) continue;
                string root = drive.RootDirectory.FullName;
                int? disk = partitions.TryGetValue(root[..1], out int index) ? index : null;
                bool? separate = LocalFiles.Paths.Equals(root, system) ? false : disk.HasValue && systemDisk.HasValue ? disk != systemDisk : null;
                entries.Add(new(root, drive.VolumeLabel, drive.AvailableFreeSpace, drive.TotalSize, disk, separate));
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }
        return entries.ToArray();
    }

    internal static string? SuggestedBackup(IEnumerable<DiskVolume> volumes)
    {
        var portable = Path.GetPathRoot(Environment.ProcessPath ?? Environment.SystemDirectory);
        var drive = volumes.Where(disk => disk.Separate == true)
            .OrderByDescending(disk => LocalFiles.Paths.Equals(disk.Root, portable)).ThenByDescending(disk => disk.Free).FirstOrDefault();
        return drive == null ? null : Path.Combine(drive.Root, "PostFormateo", "Respaldos");
    }

    internal static async Task<Dictionary<string, AppVersion>> Apps(CancellationToken token)
    {
        var installed = InstalledFromRegistry();
        var winget = Downloads.WinGet;
        var result = Downloads.Catalog.ToDictionary(app => app.Id, app => new AppVersion(
            installed.FirstOrDefault(item => MatchName(app.Id, item.Name)).Version, null), LocalFiles.Paths);

        if (winget != null)
        {
            var list = await Commands.Run(winget, ["list", "--source", "winget", "--accept-source-agreements", "--disable-interactivity"], token);
            if (list.Code == 0)
            {
                foreach (var line in list.Output.Split('\n'))
                {
                    var parts = Regex.Split(line.Trim(), @"\s{2,}");
                    if (parts.Length < 3 || !result.ContainsKey(parts[1])) continue;
                    result[parts[1]] = new(parts[2], parts.Length >= 5 ? parts[3] : null);
                }
            }
        }

        using var slots = new SemaphoreSlim(4);
        var versions = await Task.WhenAll(Downloads.Catalog.Where(app => result[app.Id].Latest == null).Select(async app =>
        {
            await slots.WaitAsync(token);
            try
            {
                string? version = app.Source switch
                {
                    PackageSource.WinGet when winget != null => await LatestWinGet(winget, app.Id, token),
                    PackageSource.GitHub => (await Downloads.GitHub(app, token)).Version,
                    PackageSource.Official when app.Id == "hyte-nexus" => (await Downloads.HyteNexus(token)).Version,
                    _ => null
                };
                return (app.Id, Version: version);
            }
            catch (Exception ex) when (ex is not OperationCanceledException || !token.IsCancellationRequested) { return (app.Id, Version: (string?)null); }
            finally { slots.Release(); }
        }));
        foreach (var entry in versions) result[entry.Id] = result[entry.Id] with { Latest = entry.Version };
        var gpuTool = Downloads.Catalog.Single(app => app.Portable);
        var portableDir = Path.Combine(LocalFiles.State, "Portables", gpuTool.Id.Replace('/', '-'));
        if (Directory.Exists(portableDir))
        {
            var current = Directory.EnumerateDirectories(portableDir, "v*").OrderByDescending(Directory.GetLastWriteTimeUtc).FirstOrDefault();
            if (current != null) result[gpuTool.Id] = result[gpuTool.Id] with { Installed = Path.GetFileName(current) };
        }
        return result;
    }

    private static async Task<string?> LatestWinGet(string winget, string id, CancellationToken token)
    {
        var release = await Commands.Run(winget, ["show", "--id", id, "--exact", "--source", "winget", "--accept-source-agreements", "--disable-interactivity"], token);
        if (release.Code != 0) return null;
        var version = Regex.Match(release.Output, @"(?im)^\s*(?:Version|Versi[oó]n)\s*:\s*(\S[^\r\n]*)");
        return version.Success ? version.Groups[1].Value.Trim() : null;
    }

    private static bool MatchName(string id, string name) => id switch
    {
        "root" => Regex.IsMatch(name, @"^Root(?: App)?(?: [\d.]+)?$", RegexOptions.IgnoreCase),
        "capy" => Regex.IsMatch(name, @"^Capy(?: [\d.]+)?$", RegexOptions.IgnoreCase),
        "Anthropic.Claude" => name.Equals("Claude", StringComparison.OrdinalIgnoreCase) || name.Contains("Claude Desktop", StringComparison.OrdinalIgnoreCase),
        "Microsoft.VisualStudioCode" => name.Contains("Visual Studio Code", StringComparison.OrdinalIgnoreCase),
        "Guru3D.Afterburner" => name.Contains("MSI Afterburner", StringComparison.OrdinalIgnoreCase),
        "Guru3D.RTSS" => name.Contains("RivaTuner Statistics Server", StringComparison.OrdinalIgnoreCase),
        "EpicGames.EpicGamesLauncher" => name.Contains("Epic Games Launcher", StringComparison.OrdinalIgnoreCase),
        "RiotGames.LeagueOfLegends.LA2" => name.Contains("League of Legends", StringComparison.OrdinalIgnoreCase),
        "ElementLabs.LMStudio" => name.Contains("LM Studio", StringComparison.OrdinalIgnoreCase),
        "OBSProject.OBSStudio" => name.Contains("OBS Studio", StringComparison.OrdinalIgnoreCase),
        "Bambulab.Bambustudio" => name.Contains("Bambu Studio", StringComparison.OrdinalIgnoreCase),
        "Adobe.CreativeCloud" => name.Contains("Adobe Creative Cloud", StringComparison.OrdinalIgnoreCase),
        "CloneHeroTeam.CloneHero" => name.Contains("Clone Hero", StringComparison.OrdinalIgnoreCase),
        "hyte-nexus" => name.Contains("HYTE Nexus", StringComparison.OrdinalIgnoreCase),
        "Logitech.GHUB" => name.Contains("Logitech G HUB", StringComparison.OrdinalIgnoreCase),
        "Logitech.OptionsPlus" => name.Contains("Logi Options+", StringComparison.OrdinalIgnoreCase),
        "Corsair.iCUE.5" => name.Contains("CORSAIR iCUE", StringComparison.OrdinalIgnoreCase),
        "SteelSeries.GG" => name.Contains("SteelSeries GG", StringComparison.OrdinalIgnoreCase),
        "Elgato.StreamDeck" => name.Contains("Elgato Stream Deck", StringComparison.OrdinalIgnoreCase),
        "Elgato.WaveLink" => name.Contains("Elgato Wave Link", StringComparison.OrdinalIgnoreCase),
        "DBeaver.DBeaver.Community" => name.Contains("DBeaver", StringComparison.OrdinalIgnoreCase),
        "AppWork.JDownloader" => name.Contains("JDownloader", StringComparison.OrdinalIgnoreCase),
        "9PFHDD62MXS1" => name.Contains("Apple Music", StringComparison.OrdinalIgnoreCase),
        _ => name.StartsWith(id.Split('/', '.')[^1], StringComparison.OrdinalIgnoreCase)
    };

    private static List<(string Name, string? Version)> InstalledFromRegistry()
    {
        var installed = new List<(string, string?)>();
        const string path = @"Software\Microsoft\Windows\CurrentVersion\Uninstall";
        foreach (var hive in new[] { RegistryHive.CurrentUser, RegistryHive.LocalMachine })
            foreach (var view in new[] { RegistryView.Registry64, RegistryView.Registry32 })
            {
                using var root = RegistryKey.OpenBaseKey(hive, view);
                using var uninstall = root.OpenSubKey(path);
                foreach (var name in uninstall?.GetSubKeyNames() ?? [])
                {
                    using var program = uninstall?.OpenSubKey(name);
                    if (program?.GetValue("DisplayName") is string label)
                        installed.Add((label, program.GetValue("DisplayVersion") as string ?? "Instalado"));
                }
            }
        return installed;
    }
}
