using System.Text.Json;
using System.Text.RegularExpressions;

namespace PostFormateo;

internal sealed record Hardware(string Manufacturer, string Board, string Revision, string Computer, int Build, HardwareDevice[] Devices);
internal sealed record HardwareDevice(string Name, string Class, string Id);
internal sealed record DriverUpdate(string Id, int Revision, string Name, string Class, string Provider, string HardwareId, bool Downloaded);
internal sealed record AsusDriver(string Category, string Name, string Date, string Match, DownloadAsset Asset);

internal static class Drivers
{
    private const string AsusModel = "TUF GAMING X870-PLUS WIFI";
    internal const string AsusPage = "https://www.asus.com/supportonly/tuf%20gaming%20x870-plus%20wifi/helpdesk_download/";
    private const string AsusApi = "https://www.asus.com/support/webapi/ProductV2/GetPDDrivers?website=global&model=tuf-gaming-x870-plus-wifi&pdhashedid=fkrvv73vtyphixvo&pdid=29156&cpu=&osid=52&siteID=www&sitelang=";
    private static readonly string[] AsusCategories = ["LAN", "Wireless", "Chipset", "Audio", "VGA Drivers", "USB", "Bluetooth"];

    internal static async Task<Hardware> Detect(CancellationToken token)
    {
        var result = await Commands.PowerShell("""
            $b=Get-CimInstance Win32_BaseBoard | Select-Object -First 1
            $c=Get-CimInstance Win32_ComputerSystem
            $o=Get-CimInstance Win32_OperatingSystem
            $d=@(Get-CimInstance Win32_PnPEntity | Where-Object { $_.Present -and $_.DeviceID -match '^(PCI|USB|HDAUDIO)\\' } |
                ForEach-Object { @{Name=[string]$_.Name; Class=[string]$_.PNPClass; Id=[string]$_.DeviceID} })
            @{Manufacturer=[string]$b.Manufacturer;Board=([string]$b.Product).Trim();Revision=[string]$b.Version;Computer="$($c.Manufacturer) $($c.Model)";Build=[int]$o.BuildNumber;Devices=$d} |
                ConvertTo-Json -Compress -Depth 4
            """, token);
        return JsonSerializer.Deserialize<Hardware>(Commands.Require(result)) ?? throw new IOException("Windows no devolvió el inventario.");
    }

    internal static bool AsusSupported(Hardware hardware) =>
        LocalFiles.Paths.Equals(hardware.Board, AsusModel) && hardware.Manufacturer.Contains("ASUS", StringComparison.OrdinalIgnoreCase) &&
        hardware.Build >= 22000 && !Downloads.Arm;

    internal static async Task<AsusDriver[]> Asus(Hardware hardware, CancellationToken token)
    {
        if (!AsusSupported(hardware)) throw new IOException("El catálogo integrado de ASUS requiere la TUF GAMING X870-PLUS WIFI con Windows 11 x64.");
        using var json = await Downloads.Query(AsusApi, ["www.asus.com"], token);
        return ParseAsus(json.RootElement, hardware);
    }

    internal static AsusDriver[] ParseAsus(JsonElement json, Hardware hardware)
    {
        var result = json.GetProperty("Result");
        if (!LocalFiles.Paths.Equals(result.GetProperty("Model").GetString(), AsusModel))
            throw new IOException("El catálogo de ASUS devolvió un modelo diferente.");
        var entries = new List<AsusDriver>();
        var mediaTek = hardware.Devices.Any(d => d.Class is "Net" or "Bluetooth" &&
            (d.Id.StartsWith(@"PCI\VEN_14C3", StringComparison.OrdinalIgnoreCase) || d.Name.Contains("MediaTek", StringComparison.OrdinalIgnoreCase)));
        var realtek = hardware.Devices.Any(d => d.Id.StartsWith(@"PCI\VEN_10EC&DEV_8922", StringComparison.OrdinalIgnoreCase) ||
            d.Name.Contains("RTL8922", StringComparison.OrdinalIgnoreCase));
        var lan = hardware.Devices.Any(d => d.Id.StartsWith(@"PCI\VEN_10EC&DEV_8125", StringComparison.OrdinalIgnoreCase));
        var amdGraphics = hardware.Devices.Any(d => d.Class == "Display" && d.Id.StartsWith(@"PCI\VEN_1002", StringComparison.OrdinalIgnoreCase));
        foreach (var section in result.GetProperty("Obj").EnumerateArray())
        {
            var category = section.GetProperty("Name").GetString()!;
            if (!AsusCategories.Contains(category)) continue;
            var variants = new HashSet<string>(LocalFiles.Paths);
            foreach (var file in section.GetProperty("Files").EnumerateArray())
            {
                var name = file.GetProperty("Title").GetString()!;
                var sha = file.GetProperty("sha256").GetString();
                var version = file.GetProperty("Version").GetString()!;
                var release = file.GetProperty("ReleaseDate").GetString()!;
                var reference = file.GetProperty("DownloadUrl").GetProperty("Global").GetString();
                if (sha == null || !Regex.IsMatch(sha, "^[0-9a-fA-F]{64}$") || string.IsNullOrWhiteSpace(reference) ||
                    !Uri.TryCreate(new Uri("https://dlcdnets.asus.com/"), reference, out var url) ||
                    url.Scheme != "https" || !new[] { "dlcdnets.asus.com", "dlcdnws.asus.com" }.Contains(url.Host, LocalFiles.Paths) ||
                    !url.AbsolutePath.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)) continue;
                string variant = category is "Wireless" or "Bluetooth" or "USB" ? name.Split(' ', StringSplitOptions.RemoveEmptyEntries)[0] : category;
                if (category == "Chipset" && !name.Contains("Chipset", StringComparison.OrdinalIgnoreCase)) continue;
                if (!variants.Add(variant)) continue;
                string match = category switch
                {
                    "Wireless" or "Bluetooth" when LocalFiles.Paths.Equals(variant, "MediaTek") && mediaTek => "MediaTek detectado",
                    "Wireless" or "Bluetooth" when LocalFiles.Paths.Equals(variant, "Realtek") && realtek => "Realtek RTL8922 detectado",
                    "Wireless" or "Bluetooth" => "Variante sin confirmar",
                    "LAN" when lan => "Realtek RTL8125 detectado",
                    "VGA Drivers" when amdGraphics => "Gráficos AMD detectados",
                    "VGA Drivers" or "USB" => "Confirmá el dispositivo",
                    _ => "Catálogo de la placa"
                };
                var asset = new DownloadAsset(version, Uri.UnescapeDataString(Path.GetFileName(url.AbsolutePath)), url, sha, ["dlcdnets.asus.com", "dlcdnws.asus.com"]);
                entries.Add(new(category, name, release, match, asset));
            }
        }
        if (entries.Count == 0) throw new IOException("ASUS no devolvió paquetes con SHA-256 para esta placa. Abrí la página de soporte.");
        return entries.ToArray();
    }

    internal static async Task<int> DownloadAsus(IEnumerable<AsusDriver> drivers, string folder, Action<string> log, CancellationToken token)
    {
        int errors = 0;
        var output = LocalFiles.Child(folder, "ASUS-X870-PLUS-WIFI");
        foreach (var driver in drivers)
        {
            token.ThrowIfCancellationRequested();
            log("ASUS · " + driver.Name);
            try { await Downloads.Save(driver.Asset, output, log, token); }
            catch (Exception ex) when (ex is not OperationCanceledException || !token.IsCancellationRequested) { errors++; log(ex.Message); }
        }
        return errors;
    }

    private const string ScanScript = """
        $session=New-Object -ComObject Microsoft.Update.Session
        $session.ClientApplicationID='Post Formateo'
        $found=$session.CreateUpdateSearcher().Search("IsInstalled=0 and IsHidden=0 and Type='Driver'")
        if($found.ResultCode -ne 2 -and $found.ResultCode -ne 3){throw "Windows Update devolvió $($found.ResultCode)"}
        """;

    internal static async Task<DriverUpdate[]> Scan(CancellationToken token)
    {
        var json = Commands.Require(await Commands.PowerShell(ScanScript + "\n" + """
            $items=@(foreach($entry in $found.Updates){
                if($entry.DriverClass -eq 'Firmware' -or $entry.Title -match '\b(firmware|UEFI|BIOS)\b'){continue}
                @{Id=$entry.Identity.UpdateID;Revision=[int]$entry.Identity.RevisionNumber;Name=$entry.Title;Class=[string]$entry.DriverClass;Provider=[string]$entry.DriverProvider;HardwareId=[string]$entry.DriverHardwareID;Downloaded=[bool]$entry.IsDownloaded}
            })
            ConvertTo-Json -InputObject $items -Compress
            """, token));
        return JsonSerializer.Deserialize<DriverUpdate[]>(json) ?? [];
    }

    internal static async Task<int> ApplyUpdate(IEnumerable<DriverUpdate> updates, bool install, Action<string> log, CancellationToken token)
    {
        if (!WindowsSetup.IsAdmin) throw new IOException("Abrí Post Formateo como administrador para descargar o instalar desde Windows Update.");
        var selections = JsonSerializer.Serialize(updates.Select(u => new { u.Id, u.Revision, u.Name }).ToArray());
        var result = await Commands.PowerShell(ScanScript + "\n" + """
            $selected=ConvertFrom-Json $env:POSTFORMATEO_UPDATES
            $errors=0
            foreach($wanted in $selected) {
                try {
                    $entry=$null
                    foreach($candidate in $found.Updates) {
                        if($candidate.Identity.UpdateID -eq $wanted.Id -and $candidate.Identity.RevisionNumber -eq $wanted.Revision){$entry=$candidate; break}
                    }
                    if(!$entry){throw 'Ya no está disponible. Volvé a buscar.'}
                    if($entry.DriverClass -eq 'Firmware' -or $entry.Title -match '\b(firmware|UEFI|BIOS)\b'){throw 'Actualización excluida'}
                    if(!$entry.EulaAccepted){$entry.AcceptEula()}
                    $collection=New-Object -ComObject Microsoft.Update.UpdateColl
                    [void]$collection.Add($entry)
                    if(!$entry.IsDownloaded){
                        $downloader=$session.CreateUpdateDownloader()
                        $downloader.Updates=$collection
                        $result=$downloader.Download()
                        if($result.ResultCode -ne 2 -or !$entry.IsDownloaded){throw "Descarga: código $($result.ResultCode), HRESULT $($result.HResult)"}
                    }
                    if($env:POSTFORMATEO_INSTALL -eq '1'){
                        $installer=$session.CreateUpdateInstaller()
                        $installer.Updates=$collection
                        if($installer.RebootRequiredBeforeInstallation){throw 'Windows requiere un reinicio previo.'}
                        $result=$installer.Install()
                        if($result.ResultCode -ne 2){throw "Instalación: código $($result.ResultCode), HRESULT $($result.HResult)"}
                        if($result.RebootRequired){ Write-Output "$($entry.Title): instalado. Windows solicita reiniciar." }
                        else{ Write-Output "$($entry.Title): instalado." }
                    }else{ Write-Output "$($entry.Title): en la caché de Windows Update." }
                } catch {
                    Write-Output "$($wanted.Name): $($_.Exception.Message)"
                    $errors++
                }
            }
            exit ([Math]::Min($errors,125))
            """, token, new Dictionary<string, string> { ["POSTFORMATEO_UPDATES"] = selections, ["POSTFORMATEO_INSTALL"] = install ? "1" : "0" });
        log(result.Code > 0 ? result.Details : result.Output);
        return result.Code;
    }

    internal static async Task<string> Export(string baseDirectory, Action<string> log, CancellationToken token)
    {
        if (!WindowsSetup.IsAdmin) throw new IOException("PnPUtil necesita permisos de administrador.");
        var folder = LocalFiles.Child(baseDirectory, $"Drivers-{DateTime.Now:yyyyMMdd-HHmmss}-{Guid.NewGuid().ToString("N")[..6]}");
        LocalFiles.PrepareDirectory(folder);
        var result = await Commands.Run(Commands.Tool("pnputil.exe"), ["/export-driver", "*", folder], token);
        log(Commands.Require(result));
        if (!Directory.EnumerateFiles(folder, "*.inf", SearchOption.AllDirectories).Any())
            throw new IOException("La exportación no contiene archivos INF.");
        log("Drivers exportados a " + folder);
        return folder;
    }

    internal static async Task<int> Import(string folder, Action<string> log, CancellationToken token)
    {
        if (!WindowsSetup.IsAdmin) throw new IOException("PnPUtil necesita permisos de administrador.");
        LocalFiles.CheckPath(folder);
        var issues = new List<string>();
        bool found = false;
        foreach (var item in LocalFiles.Walk(folder, (_, _) => true, issues.Add, token))
            if (File.Exists(item) && Path.GetExtension(item).Equals(".inf", StringComparison.OrdinalIgnoreCase)) found = true;
        if (issues.Count > 0) throw new IOException("La carpeta de controladores incluye rutas inaccesibles o enlaces: " + issues[0]);
        if (!found) throw new IOException("La carpeta elegida no contiene archivos INF accesibles.");
        // PnPUtil performs signature checks and applies its normal device ranking.
        var result = await Commands.Run(Commands.Tool("pnputil.exe"), ["/add-driver", Path.Combine(folder, "*.inf"), "/subdirs", "/install"], token);
        if (result.Code is 1641 or 3010) { log(result.Details); log("Windows solicita reiniciar."); return 0; }
        log(Commands.Require(result));
        return 0;
    }
}
