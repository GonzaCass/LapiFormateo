using System.IO.Compression;
using System.Security;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace PostFormateo;

internal sealed record UsbDrive(int Number, string FriendlyName, long Size, string[] Letters, string BusType);
internal sealed record IsoInfo(string Path, string Name, long Size, string ImageFile, long ImageSize, bool NeedsSplit, string[] Editions);
internal sealed record LinuxDistro(string Id, string Name, string Category, string Description, string Url);
internal sealed record WindowsVersion(string Id, string Name, string Era, string Tag, string Description, string Url, bool SupportsUnattend, string[] Architectures);
internal sealed record LinuxImageInfo(string Path, string Name, long Size, string Format, bool Compressed);

internal sealed record UnattendOptions(
    bool BypassRequirements,
    bool BypassMicrosoftAccount,
    bool SkipPrivacy,
    bool DisableTelemetry,
    bool DisableAiBloat,
    bool RemoveBloatApps,
    bool GamingPerformance,
    bool ClassicExplorer,
    bool CopyAppToUsb,
    string[] BloatPackages,
    string? LocalUser);

internal static class UsbMedia
{
    internal const string Windows11DownloadPage = "https://www.microsoft.com/software-download/windows11";
    private const long Fat32Limit = 4_294_967_295L;

    internal static readonly WindowsVersion[] WindowsVersions =
    [
        new("win11", "Windows 11", "Actual", "Oficial · Debloat", "64 bits · UEFI + autounattend.xml", "https://www.microsoft.com/software-download/windows11", true, ["x64"]),
        new("win10", "Windows 10", "Estable", "Oficial · Debloat", "64 / 32 bits · UEFI + autounattend.xml", "https://www.microsoft.com/software-download/windows10ISO", true, ["x64", "x86"]),
        new("win81", "Windows 8.1", "Legado", "Archivo · 64/32b", "Liviano · equipos de 2013–2016", "https://archive.org/search?query=windows+8.1+iso", false, ["x64", "x86"]),
        new("win8", "Windows 8", "Legado", "Archivo · 64/32b", "ISO histórica · equipos antiguos o VM", "https://archive.org/search?query=windows+8+iso", false, ["x64", "x86"]),
        new("win7", "Windows 7 SP1", "Legado", "Archivo · 64/32b", "El clásico de escritorio · Legacy/VM", "https://archive.org/search?query=windows+7+sp1+iso", false, ["x64", "x86"]),
        new("winvista", "Windows Vista", "Legado", "Archivo · 64/32b", "Aero clásico · colección o VM", "https://archive.org/search?query=windows+vista+sp2+iso", false, ["x64", "x86"]),
        new("winxp", "Windows XP SP3", "Retro", "Archivo · 32/64b", "Retro gaming y hardware clásico / VM", "https://archive.org/search?query=windows+xp+sp3+iso", false, ["x86", "x64"]),
        new("win98", "Windows 98 SE", "Retro", "Archivo · 32b", "Juegos DOS/Win9x · hardware retro / VM", "https://archive.org/search?query=windows+98+second+edition+iso", false, ["x86"]),
        new("win95", "Windows 95", "Retro", "Archivo · 32b", "Clásico 1995 · preservación y VM", "https://archive.org/search?query=windows+95+osr2+iso", false, ["x86"])
    ];

    internal static string UrlForArch(WindowsVersion version, string? arch)
    {
        if (string.IsNullOrWhiteSpace(arch) || !version.Url.Contains("archive.org/search?query=", StringComparison.OrdinalIgnoreCase))
            return version.Url;
        var clean = arch.Equals("x64", StringComparison.OrdinalIgnoreCase) ? "64+bit" : arch.Equals("x86", StringComparison.OrdinalIgnoreCase) ? "32+bit" : null;
        return clean == null ? version.Url : version.Url + "+" + clean;
    }

    internal static readonly LinuxDistro[] LinuxDistros =
    [
        new("ubuntu", "Ubuntu Desktop", "Linux", "Distribución estándar y muy compatible · LTS y última versión.", "https://ubuntu.com/download/desktop"),
        new("mint", "Linux Mint", "Linux", "Cinnamon / MATE / Xfce · ideal viniendo de Windows.", "https://linuxmint.com/download.php"),
        new("cachyos", "CachyOS", "Linux", "Basada en Arch · kernel optimizado para gaming y CPU modernas.", "https://cachyos.org/download/"),
        new("debian", "Debian", "Linux", "Estable, limpia y liviana · base clásica de Linux.", "https://www.debian.org/download"),
        new("centos", "CentOS Stream", "Linux", "Distribución empresarial compatible con el ecosistema RHEL.", "https://www.centos.org/download/"),
        new("popos", "Pop!_OS", "Linux", "Basada en Ubuntu con ISO dedicada para GPUs NVIDIA y AMD.", "https://system76.com/pop/download/"),
        new("fedora", "Fedora Workstation", "Linux", "Moderna, veloz y con kernels/paquetes siempre al día.", "https://fedoraproject.org/workstation/download"),
        new("arch", "Arch Linux", "Linux", "Minimalista y rolling release para instalaciones a medida.", "https://archlinux.org/download/"),
        new("batocera", "Batocera.linux", "Retro Gaming", "Sistema consola retro plug-and-play · acepta .img.gz directo.", "https://batocera.org/download"),
        new("recalbox", "Recalbox", "Retro Gaming", "Emulación retro para PC y mini-PC · imagen .img / .img.gz.", "https://www.recalbox.com/download/")
    ];

    internal static readonly string[] DefaultBloatPackages =
    [
        "Clipchamp.Clipchamp", "Microsoft.BingNews", "Microsoft.BingWeather",
        "Microsoft.MicrosoftSolitaireCollection", "Microsoft.WindowsFeedbackHub",
        "Microsoft.Todos", "Microsoft.OutlookForWindows", "Microsoft.YourPhone",
        "Microsoft.WindowsMaps", "Microsoft.Copilot", "MSTeams",
        "Microsoft.MicrosoftOfficeHub", "Microsoft.GetHelp", "Microsoft.Getstarted",
        "MicrosoftCorporationII.QuickAssist", "Microsoft.PowerAutomateDesktop",
        "Microsoft.People", "Microsoft.BingSearch", "MicrosoftCorporationII.MicrosoftFamily"
    ];

    internal static async Task<UsbDrive[]> ListDrives(CancellationToken token)
    {
        var res = await Commands.PowerShell("""
            $disks = @(Get-Disk | Where-Object {
                $_.BusType -eq 'USB' -and -not $_.IsSystem -and -not $_.IsBoot -and $_.OperationalStatus -eq 'Online' -and $_.Size -gt 0
            } | ForEach-Object {
                $d = $_
                $letters = @(Get-Partition -DiskNumber $d.Number -ErrorAction SilentlyContinue | Where-Object DriveLetter | ForEach-Object { "$($_.DriveLetter):\" })
                @{
                    Number = [int]$d.Number
                    FriendlyName = ([string]$d.FriendlyName).Trim()
                    Size = [long]$d.Size
                    Letters = $letters
                    BusType = [string]$d.BusType
                }
            })
            ConvertTo-Json -InputObject $disks -Compress -Depth 4
            """, token);
        var output = Commands.Require(res);
        if (string.IsNullOrWhiteSpace(output)) return [];
        return JsonSerializer.Deserialize<UsbDrive[]>(output) ?? [];
    }

    internal static async Task<IsoInfo> InspectIso(string isoPath, CancellationToken token)
    {
        isoPath = LocalFiles.Full(isoPath);
        if (!File.Exists(isoPath) || !isoPath.EndsWith(".iso", StringComparison.OrdinalIgnoreCase))
            throw new IOException("Elegí un archivo .iso válido de Windows.");
        LocalFiles.CheckPath(isoPath);

        var res = await Commands.PowerShell("""
            $iso = $env:POSTFORMATEO_ISO
            $mounted = $null
            try {
                $mounted = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop
                $vol = $mounted | Get-Volume | Select-Object -First 1
                if (-not $vol -or -not $vol.DriveLetter) { throw 'No se pudo obtener la unidad de la ISO.' }
                $root = "$($vol.DriveLetter):\"
                $wim = Join-Path $root 'sources\install.wim'
                $esd = Join-Path $root 'sources\install.esd'
                $img = if (Test-Path $wim) { $wim } elseif (Test-Path $esd) { $esd } else { throw 'La ISO no contiene sources\install.wim ni sources\install.esd. Verificá que sea una imagen oficial de Windows.' }
                $imgInfo = Get-Item $img
                $dismOut = & "$env:SystemRoot\System32\dism.exe" /English /Get-WimInfo "/WimFile:$img" 2>&1
                $editions = @($dismOut | ForEach-Object { if ($_ -match '^\s*Name\s*:\s*(.+)$') { $Matches[1].Trim() } })
                @{
                    Path = $iso
                    Name = [System.IO.Path]::GetFileName($iso)
                    Size = [long](Get-Item $iso).Length
                    ImageFile = [System.IO.Path]::GetFileName($img)
                    ImageSize = [long]$imgInfo.Length
                    NeedsSplit = ([long]$imgInfo.Length -gt 4294967295)
                    Editions = $editions
                } | ConvertTo-Json -Compress -Depth 3
            }
            finally {
                if ($mounted) { Dismount-DiskImage -ImagePath $iso -ErrorAction SilentlyContinue | Out-Null }
            }
            """, token, new Dictionary<string, string> { ["POSTFORMATEO_ISO"] = isoPath });

        return JsonSerializer.Deserialize<IsoInfo>(Commands.Require(res))
            ?? throw new IOException("No se pudo leer la información de la ISO.");
    }

    internal static string BuildAutounattendXml(UnattendOptions opts)
    {
        var peCommands = new List<(string Desc, string Cmd)>();
        if (opts.BypassRequirements)
        {
            peCommands.Add(("Bypass TPM 2.0", @"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassTPMCheck /t REG_DWORD /d 1 /f"));
            peCommands.Add(("Bypass Secure Boot", @"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassSecureBootCheck /t REG_DWORD /d 1 /f"));
            peCommands.Add(("Bypass RAM Check", @"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassRAMCheck /t REG_DWORD /d 1 /f"));
            peCommands.Add(("Bypass CPU Check", @"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassCPUCheck /t REG_DWORD /d 1 /f"));
            peCommands.Add(("Bypass Storage Check", @"reg add HKLM\SYSTEM\Setup\LabConfig /v BypassStorageCheck /t REG_DWORD /d 1 /f"));
        }

        var specializeCommands = new List<(string Desc, string Cmd)>();
        if (opts.BypassMicrosoftAccount)
        {
            specializeCommands.Add(("BypassNRO Local Account", @"reg add HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\OOBE /v BypassNRO /t REG_DWORD /d 1 /f"));
        }
        if (opts.DisableTelemetry || opts.DisableAiBloat || opts.RemoveBloatApps || opts.GamingPerformance)
        {
            specializeCommands.Add(("PostFormateo System Debloat",
                @"powershell.exe -NoProfile -ExecutionPolicy Bypass -Command ""Get-Volume | Where-Object DriveLetter | ForEach-Object { $p = Join-Path ($_.DriveLetter + ':\') 'PostFormateo\debloat-oobe.ps1'; if (Test-Path $p) { & $p } }"""));
        }

        var firstLogonCommands = new List<(string Desc, string Cmd)>();
        if (opts.DisableTelemetry || opts.DisableAiBloat || opts.GamingPerformance || opts.ClassicExplorer)
        {
            firstLogonCommands.Add(("PostFormateo User Tweaks",
                @"powershell.exe -NoProfile -ExecutionPolicy Bypass -Command ""Get-Volume | Where-Object DriveLetter | ForEach-Object { $p = Join-Path ($_.DriveLetter + ':\') 'PostFormateo\debloat-user.ps1'; if (Test-Path $p) { & $p } }"""));
        }

        var sb = new StringBuilder();
        sb.AppendLine("""<?xml version="1.0" encoding="utf-8"?>""");
        sb.AppendLine("""<!-- Generado por Post Formateo · Personalización oficial de instalación de Windows 11 -->""");
        sb.AppendLine("""<unattend xmlns="urn:schemas-microsoft-com:unattend">""");

        // 1. windowsPE pass
        if (peCommands.Count > 0)
        {
            sb.AppendLine("""  <settings pass="windowsPE">""");
            sb.AppendLine("""    <component name="Microsoft-Windows-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">""");
            sb.AppendLine("""      <RunSynchronous>""");
            for (int i = 0; i < peCommands.Count; i++)
            {
                sb.AppendLine($"""        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">""");
                sb.AppendLine($"""          <Order>{i + 1}</Order>""");
                sb.AppendLine($"""          <Description>{Xml(peCommands[i].Desc)}</Description>""");
                sb.AppendLine($"""          <Path>{Xml(peCommands[i].Cmd)}</Path>""");
                sb.AppendLine("""        </RunSynchronousCommand>""");
            }
            sb.AppendLine("""      </RunSynchronous>""");
            sb.AppendLine("""    </component>""");
            sb.AppendLine("""  </settings>""");
        }

        // 2. specialize pass
        if (specializeCommands.Count > 0)
        {
            sb.AppendLine("""  <settings pass="specialize">""");
            sb.AppendLine("""    <component name="Microsoft-Windows-Deployment" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">""");
            sb.AppendLine("""      <RunSynchronous>""");
            for (int i = 0; i < specializeCommands.Count; i++)
            {
                sb.AppendLine($"""        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">""");
                sb.AppendLine($"""          <Order>{i + 1}</Order>""");
                sb.AppendLine($"""          <Description>{Xml(specializeCommands[i].Desc)}</Description>""");
                sb.AppendLine($"""          <Path>{Xml(specializeCommands[i].Cmd)}</Path>""");
                sb.AppendLine("""        </RunSynchronousCommand>""");
            }
            sb.AppendLine("""      </RunSynchronous>""");
            sb.AppendLine("""    </component>""");
            sb.AppendLine("""  </settings>""");
        }

        // 3. oobeSystem pass
        sb.AppendLine("""  <settings pass="oobeSystem">""");
        sb.AppendLine("""    <component name="Microsoft-Windows-Shell-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">""");
        sb.AppendLine("""      <OOBE>""");
        sb.AppendLine("""        <HideEULAPage>true</HideEULAPage>""");
        sb.AppendLine("""        <HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>""");
        if (opts.BypassMicrosoftAccount)
        {
            sb.AppendLine("""        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>""");
            sb.AppendLine("""        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>""");
        }
        if (opts.SkipPrivacy)
        {
            sb.AppendLine("""        <ProtectYourPC>3</ProtectYourPC>""");
        }
        sb.AppendLine("""      </OOBE>""");

        var user = SanitizeUser(opts.LocalUser);
        if (!string.IsNullOrEmpty(user))
        {
            sb.AppendLine("""      <UserAccounts>""");
            sb.AppendLine("""        <LocalAccounts>""");
            sb.AppendLine("""          <LocalAccount wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">""");
            sb.AppendLine($"""            <Name>{Xml(user)}</Name>""");
            sb.AppendLine($"""            <DisplayName>{Xml(user)}</DisplayName>""");
            sb.AppendLine("""            <Group>Administrators</Group>""");
            sb.AppendLine("""            <Password><Value></Value><PlainText>true</PlainText></Password>""");
            sb.AppendLine("""          </LocalAccount>""");
            sb.AppendLine("""        </LocalAccounts>""");
            sb.AppendLine("""      </UserAccounts>""");
        }

        if (firstLogonCommands.Count > 0)
        {
            sb.AppendLine("""      <FirstLogonCommands>""");
            for (int i = 0; i < firstLogonCommands.Count; i++)
            {
                sb.AppendLine($"""        <SynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State">""");
                sb.AppendLine($"""          <Order>{i + 1}</Order>""");
                sb.AppendLine($"""          <Description>{Xml(firstLogonCommands[i].Desc)}</Description>""");
                sb.AppendLine($"""          <CommandLine>{Xml(firstLogonCommands[i].Cmd)}</CommandLine>""");
                sb.AppendLine("""        </SynchronousCommand>""");
            }
            sb.AppendLine("""      </FirstLogonCommands>""");
        }

        sb.AppendLine("""    </component>""");
        sb.AppendLine("""  </settings>""");
        sb.AppendLine("""</unattend>""");
        return sb.ToString();
    }

    internal static string BuildSystemDebloatScript(UnattendOptions opts)
    {
        var sb = new StringBuilder();
        sb.AppendLine("# Post Formateo — Debloat automático durante la instalación de Windows (fase specialize)");
        sb.AppendLine("$ErrorActionPreference = 'SilentlyContinue'");
        sb.AppendLine("function Set-Reg($Path, $Name, $Value) { if (-not (Test-Path $Path)) { New-Item -Path $Path -Force | Out-Null }; Set-ItemProperty -Path $Path -Name $Name -Type DWord -Value $Value -Force }");
        sb.AppendLine();

        if (opts.DisableTelemetry)
        {
            sb.AppendLine("# Telemetría y Consumer Features");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' 'AllowTelemetry' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\DataCollection' 'DoNotShowFeedbackNotifications' 1");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent' 'DisableWindowsConsumerFeatures' 1");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\CloudContent' 'DisableSoftLanding' 1");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' 'EnableActivityFeed' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' 'PublishUserActivities' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\System' 'UploadUserActivities' 0");
            sb.AppendLine("foreach ($svc in @('DiagTrack','dmwappushservice','WerSvc','MapsBroker')) { Stop-Service $svc -Force; Set-Service $svc -StartupType Disabled }");
            sb.AppendLine();
        }

        if (opts.DisableAiBloat)
        {
            sb.AppendLine("# IA y Bloatware (Copilot, Recall, Widgets, Edge)");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot' 'TurnOffWindowsCopilot' 1");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI' 'DisableAIDataAnalysis' 1");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\WindowsAI' 'AllowRecallEnablement' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Dsh' 'AllowNewsAndInterests' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' 'StartupBoostEnabled' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' 'BackgroundModeEnabled' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' 'HubsSidebarEnabled' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' 'EdgeShoppingAssistantEnabled' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' 'DiagnosticData' 0");
            sb.AppendLine();
        }

        if (opts.GamingPerformance)
        {
            sb.AppendLine("# Rendimiento y Gaming");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' 'AllowGameDVR' 0");
            sb.AppendLine(@"Set-Reg 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\AppPrivacy' 'LetAppsRunInBackground' 2");
            sb.AppendLine(@"$dup = powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61");
            sb.AppendLine(@"if ($dup -match '([0-9a-fA-F-]{36})') { powercfg /setactive $Matches[1] }");
            sb.AppendLine();
        }

        if (opts.RemoveBloatApps)
        {
            var pkgs = (opts.BloatPackages is { Length: > 0 } ? opts.BloatPackages : DefaultBloatPackages)
                .Where(p => Regex.IsMatch(p, @"^[A-Za-z0-9._-]+$"))
                .Distinct(StringComparer.OrdinalIgnoreCase)
                .ToArray();
            sb.AppendLine("# Eliminar paquetes aprovisionados (bloatware) para todos los usuarios");
            sb.AppendLine("$remove = @(" + string.Join(", ", pkgs.Select(p => $"'{p}'")) + ")");
            sb.AppendLine("Get-AppxProvisionedPackage -Online | Where-Object { $remove -contains $_.DisplayName } | ForEach-Object { Remove-AppxProvisionedPackage -Online -PackageName $_.PackageName | Out-Null }");
            sb.AppendLine("Get-AppxPackage -AllUsers | Where-Object { $remove -contains $_.Name } | ForEach-Object { Remove-AppxPackage -Package $_.PackageFullName -AllUsers | Out-Null }");
        }
        return sb.ToString();
    }

    internal static string BuildUserDebloatScript(UnattendOptions opts)
    {
        var sb = new StringBuilder();
        sb.AppendLine("# Post Formateo — Ajustes de usuario en el primer inicio de sesión");
        sb.AppendLine("$ErrorActionPreference = 'SilentlyContinue'");
        sb.AppendLine("function Set-Reg($Path, $Name, $Value) { if (-not (Test-Path $Path)) { New-Item -Path $Path -Force | Out-Null }; Set-ItemProperty -Path $Path -Name $Name -Type DWord -Value $Value -Force }");
        sb.AppendLine();

        if (opts.DisableTelemetry)
        {
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo' 'Enabled' 0");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Privacy' 'TailoredExperiencesWithDiagnosticDataEnabled' 0");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'Start_TrackProgs' 0");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SubscribedContent-338389Enabled' 0");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\ContentDeliveryManager' 'SubscribedContent-310093Enabled' 0");
        }
        if (opts.DisableAiBloat)
        {
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot' 'TurnOffWindowsCopilot' 1");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Policies\Microsoft\Windows\Explorer' 'DisableSearchBoxSuggestions' 1");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Search' 'BingSearchEnabled' 0");
        }
        if (opts.GamingPerformance)
        {
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\GameBar' 'AutoGameModeEnabled' 1");
            sb.AppendLine(@"Set-Reg 'HKCU:\System\GameConfigStore' 'GameDVR_Enabled' 0");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\GameDVR' 'HistoricalCaptureEnabled' 0");
        }
        if (opts.ClassicExplorer)
        {
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced' 'HideFileExt' 0");
            sb.AppendLine(@"Set-Reg 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings' 'TaskbarEndTask' 1");
            sb.AppendLine(@"New-Item -Path 'HKCU:\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32' -Force | Set-ItemProperty -Name '(default)' -Value ''");
        }
        return sb.ToString();
    }

    internal static string ExportUnattend(string folder, UnattendOptions opts, Action<string> log)
    {
        folder = LocalFiles.Full(folder);
        LocalFiles.PrepareDirectory(folder);
        var xmlPath = LocalFiles.Child(folder, "autounattend.xml");
        File.WriteAllText(xmlPath, BuildAutounattendXml(opts), new UTF8Encoding(false));
        log("Guardado: " + xmlPath);

        var scriptsDir = LocalFiles.Child(folder, "PostFormateo");
        LocalFiles.PrepareDirectory(scriptsDir);
        var sysScript = LocalFiles.Child(scriptsDir, "debloat-oobe.ps1");
        var usrScript = LocalFiles.Child(scriptsDir, "debloat-user.ps1");
        File.WriteAllText(sysScript, BuildSystemDebloatScript(opts), new UTF8Encoding(true));
        File.WriteAllText(usrScript, BuildUserDebloatScript(opts), new UTF8Encoding(true));
        log("Scripts de debloat guardados en " + scriptsDir);

        if (opts.CopyAppToUsb && Environment.ProcessPath is string exe && File.Exists(exe))
        {
            try
            {
                var targetExe = LocalFiles.Child(scriptsDir, Path.GetFileName(exe));
                if (!LocalFiles.Paths.Equals(exe, targetExe))
                {
                    File.Copy(exe, targetExe, overwrite: true);
                    log("Copiado ejecutable portable: " + targetExe);
                }
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
            {
                log("No se pudo copiar PostFormateo.exe al destino: " + ex.Message);
            }
        }
        return folder;
    }

    internal static async Task<string> CreateBootableUsb(int diskNumber, string isoPath, UnattendOptions opts, Action<string> log, CancellationToken token)
    {
        if (!WindowsSetup.IsAdmin)
            throw new IOException("Crear un USB booteable requiere permisos de administrador.");

        var drives = await ListDrives(token);
        var target = drives.FirstOrDefault(d => d.Number == diskNumber)
            ?? throw new IOException($"El disco USB #{diskNumber} ya no está disponible o no es una unidad USB extraíble segura.");
        if (target.Size < 7L * 1024 * 1024 * 1024)
            throw new IOException("El pendrive debe tener al menos 8 GB de capacidad para una ISO de Windows 11.");

        var iso = await InspectIso(isoPath, token);
        log($"ISO verificada: {iso.Name} ({iso.ImageFile}, {iso.ImageSize / (1024 * 1024):N0} MB)");
        log($"Preparando USB #{target.Number}: {target.FriendlyName} ({target.Size / (1024 * 1024 * 1024):N0} GB)…");

        bool dualPartition = iso.NeedsSplit && iso.ImageFile.Equals("install.esd", StringComparison.OrdinalIgnoreCase);

        // Format USB safely via PowerShell
        var formatRes = await Commands.PowerShell("""
            $num = [int]$env:POSTFORMATEO_DISK
            $dual = $env:POSTFORMATEO_DUAL -eq '1'
            $disk = Get-Disk -Number $num -ErrorAction Stop
            if ($disk.BusType -ne 'USB' -or $disk.IsSystem -or $disk.IsBoot) {
                throw 'Seguridad: el disco seleccionado no es una unidad USB extraíble.'
            }
            Clear-Disk -Number $num -RemoveData -RemoveOEM -Confirm:$false
            Initialize-Disk -Number $num -PartitionStyle GPT
            if ($dual) {
                $bootPart = New-Partition -DiskNumber $num -Size 1GB -AssignDriveLetter
                Format-Volume -Partition $bootPart -FileSystem FAT32 -NewFileSystemLabel 'WIN_EFI' -Confirm:$false | Out-Null
                $dataPart = New-Partition -DiskNumber $num -UseMaximumSize -AssignDriveLetter
                Format-Volume -Partition $dataPart -FileSystem NTFS -NewFileSystemLabel 'WINDOWS11' -Confirm:$false | Out-Null
                @{ Boot = "$($bootPart.DriveLetter):\"; Data = "$($dataPart.DriveLetter):\" } | ConvertTo-Json -Compress
            } else {
                $part = New-Partition -DiskNumber $num -UseMaximumSize -AssignDriveLetter
                Format-Volume -Partition $part -FileSystem FAT32 -NewFileSystemLabel 'WINDOWS11' -Confirm:$false | Out-Null
                @{ Boot = "$($part.DriveLetter):\"; Data = "$($part.DriveLetter):\" } | ConvertTo-Json -Compress
            }
            """, token, new Dictionary<string, string>
        {
            ["POSTFORMATEO_DISK"] = diskNumber.ToString(),
            ["POSTFORMATEO_DUAL"] = dualPartition ? "1" : "0"
        });

        using var fmtJson = JsonDocument.Parse(Commands.Require(formatRes));
        string bootRoot = fmtJson.RootElement.GetProperty("Boot").GetString()!;
        string dataRoot = fmtJson.RootElement.GetProperty("Data").GetString()!;
        log(dualPartition
            ? $"USB formateado (UEFI FAT32 {bootRoot} + NTFS {dataRoot})."
            : $"USB formateado como GPT FAT32 en {dataRoot} (compatible con UEFI y Secure Boot).");

        // Mount ISO and copy files
        log("Montando ISO y copiando archivos de Windows al USB (puede demorar varios minutos)…");
        var copyRes = await Commands.PowerShell("""
            $iso = $env:POSTFORMATEO_ISO
            $bootRoot = $env:POSTFORMATEO_BOOT
            $dataRoot = $env:POSTFORMATEO_DATA
            $splitWim = $env:POSTFORMATEO_SPLIT -eq '1'
            $dual = $env:POSTFORMATEO_DUAL -eq '1'
            $mounted = $null
            try {
                $mounted = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop
                $vol = $mounted | Get-Volume | Select-Object -First 1
                $src = "$($vol.DriveLetter):\"
                if ($dual) {
                    foreach ($sub in @('boot', 'efi')) {
                        if (Test-Path (Join-Path $src $sub)) {
                            & robocopy.exe (Join-Path $src $sub) (Join-Path $bootRoot $sub) /E /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
                        }
                    }
                    New-Item -Path (Join-Path $bootRoot 'sources') -ItemType Directory -Force | Out-Null
                    Copy-Item (Join-Path $src 'sources\boot.wim') (Join-Path $bootRoot 'sources\boot.wim') -Force
                    & robocopy.exe $src $dataRoot /E /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
                    if ($LASTEXITCODE -ge 8) { throw "Robocopy falló con código $LASTEXITCODE" }
                } elseif ($splitWim) {
                    & robocopy.exe $src $dataRoot /E /XF 'install.wim' /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
                    if ($LASTEXITCODE -ge 8) { throw "Robocopy falló con código $LASTEXITCODE" }
                    $srcWim = Join-Path $src 'sources\install.wim'
                    $dstSwm = Join-Path $dataRoot 'sources\install.swm'
                    $dism = & "$env:SystemRoot\System32\dism.exe" /Split-Image "/ImageFile:$srcWim" "/SWMFile:$dstSwm" /FileSize:3800 2>&1
                    if ($LASTEXITCODE -ne 0) { throw "DISM Split-Image falló: $($dism -join ' ')" }
                } else {
                    & robocopy.exe $src $dataRoot /E /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
                    if ($LASTEXITCODE -ge 8) { throw "Robocopy falló con código $LASTEXITCODE" }
                }
                Write-Output 'Archivos de Windows copiados correctamente.'
            }
            finally {
                if ($mounted) { Dismount-DiskImage -ImagePath $iso -ErrorAction SilentlyContinue | Out-Null }
            }
            """, token, new Dictionary<string, string>
        {
            ["POSTFORMATEO_ISO"] = iso.Path,
            ["POSTFORMATEO_BOOT"] = bootRoot,
            ["POSTFORMATEO_DATA"] = dataRoot,
            ["POSTFORMATEO_SPLIT"] = (iso.NeedsSplit && !dualPartition) ? "1" : "0",
            ["POSTFORMATEO_DUAL"] = dualPartition ? "1" : "0"
        });
        log(Commands.Require(copyRes));

        // Inject autounattend.xml and debloat scripts onto USB
        ExportUnattend(dataRoot, opts, log);
        if (dualPartition && !LocalFiles.Paths.Equals(bootRoot, dataRoot))
        {
            File.WriteAllText(LocalFiles.Child(bootRoot, "autounattend.xml"), BuildAutounattendXml(opts), new UTF8Encoding(false));
        }

        log("¡USB booteable con Windows personalizado listo para usar!");
        return dataRoot;
    }

    internal static LinuxImageInfo InspectLinuxImage(string imagePath)
    {
        imagePath = LocalFiles.Full(imagePath);
        if (!File.Exists(imagePath)) throw new IOException("El archivo de imagen ya no existe.");
        LocalFiles.CheckPath(imagePath);
        var name = Path.GetFileName(imagePath);
        var lower = name.ToLowerInvariant();
        if (lower.EndsWith(".xz"))
            throw new IOException("Las imágenes .xz deben descomprimirse primero (por ejemplo con WinRAR) para obtener el archivo .img.");
        bool compressed = lower.EndsWith(".img.gz") || lower.EndsWith(".iso.gz") || lower.EndsWith(".gz");
        string format = lower.EndsWith(".iso") ? "ISO híbrida"
            : lower.EndsWith(".img") ? "Imagen cruda (.img)"
            : compressed ? "Imagen comprimida (.gz)"
            : throw new IOException("Formato no compatible. Elegí un archivo .iso, .img o .img.gz.");
        var size = new FileInfo(imagePath).Length;
        if (size < 1024 * 1024) throw new IOException("El archivo es demasiado pequeño para ser una imagen booteable.");
        return new(imagePath, name, size, format, compressed);
    }

    internal static async Task<string> FlashRawUsb(int diskNumber, string imagePath, Action<string> log, CancellationToken token)
    {
        if (!WindowsSetup.IsAdmin)
            throw new IOException("Grabar una imagen Linux o Retro Gaming en un USB requiere permisos de administrador.");

        var drives = await ListDrives(token);
        var target = drives.FirstOrDefault(d => d.Number == diskNumber)
            ?? throw new IOException($"El disco USB #{diskNumber} ya no está disponible o no es una unidad USB extraíble segura.");

        var img = InspectLinuxImage(imagePath);
        if (!img.Compressed && img.Size > target.Size)
            throw new IOException("La imagen es más grande que la capacidad del pendrive USB seleccionado.");

        log($"Imagen: {img.Name} ({img.Format}, {img.Size / (1024 * 1024):N0} MB)");
        log($"Limpiando particiones del USB #{target.Number}: {target.FriendlyName}…");

        Commands.Require(await Commands.PowerShell("""
            $num = [int]$env:POSTFORMATEO_DISK
            $disk = Get-Disk -Number $num -ErrorAction Stop
            if ($disk.BusType -ne 'USB' -or $disk.IsSystem -or $disk.IsBoot) {
                throw 'Seguridad: el disco seleccionado no es una unidad USB extraíble.'
            }
            Get-Partition -DiskNumber $num -ErrorAction SilentlyContinue | Where-Object DriveLetter | ForEach-Object {
                Remove-PartitionAccessPath -InputObject $_ -AccessPath "$($_.DriveLetter):\" -ErrorAction SilentlyContinue
            }
            Clear-Disk -Number $num -RemoveData -RemoveOEM -Confirm:$false -ErrorAction SilentlyContinue
            """, token, new Dictionary<string, string> { ["POSTFORMATEO_DISK"] = diskNumber.ToString() }));

        log($"Grabando imagen en modo bloque directo (DD) sobre \\\\.\\PhysicalDrive{diskNumber}…");
        const int blockSize = 1024 * 1024; // 1 MB aligned
        const int sectorSize = 4096;
        long written = 0;
        long nextReport = 256L * 1024 * 1024;

        using (var rawInput = new FileStream(img.Path, FileMode.Open, FileAccess.Read, FileShare.Read, blockSize))
        using (Stream source = img.Compressed ? new GZipStream(rawInput, CompressionMode.Decompress) : rawInput)
        using (var usbStream = new FileStream($@"\\.\PhysicalDrive{diskNumber}", FileMode.Open, FileAccess.Write, FileShare.ReadWrite, blockSize, FileOptions.WriteThrough))
        {
            var buffer = new byte[blockSize];
            while (true)
            {
                token.ThrowIfCancellationRequested();
                int filled = 0;
                while (filled < blockSize)
                {
                    int read = source.Read(buffer, filled, blockSize - filled);
                    if (read == 0) break;
                    filled += read;
                }
                if (filled == 0) break;

                int toWrite = filled;
                if (toWrite % sectorSize != 0)
                {
                    int padded = ((toWrite / sectorSize) + 1) * sectorSize;
                    Array.Clear(buffer, toWrite, padded - toWrite);
                    toWrite = padded;
                }
                if (written + toWrite > target.Size)
                    throw new IOException("La imagen descomprimida supera la capacidad del pendrive USB.");

                usbStream.Write(buffer, 0, toWrite);
                written += filled;
                if (written >= nextReport)
                {
                    log($"Grabado: {written / (1024 * 1024):N0} MB…");
                    nextReport += 256L * 1024 * 1024;
                }
            }
            usbStream.Flush();
        }

        await Commands.PowerShell($"Update-Disk -Number {diskNumber} -ErrorAction SilentlyContinue", token);
        log($"¡USB booteable grabado correctamente! ({written / (1024 * 1024):N0} MB escritos en {target.FriendlyName}).");
        return target.FriendlyName;
    }

    private static string? SanitizeUser(string? raw)
    {
        if (string.IsNullOrWhiteSpace(raw)) return null;
        var clean = Regex.Replace(raw.Trim(), @"[^A-Za-z0-9._ -]", "");
        return clean.Length > 20 ? clean[..20] : clean;
    }

    private static string Xml(string value) => SecurityElement.Escape(value) ?? "";
}
