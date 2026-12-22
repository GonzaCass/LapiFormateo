use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use flate2::read::GzDecoder;
use serde::Deserialize;

use crate::util;

#[derive(Clone, Debug, Deserialize)]
pub struct UsbDrive {
    #[serde(rename = "Number")]
    pub number: i32,
    #[serde(rename = "FriendlyName", default)]
    pub friendly_name: String,
    #[serde(rename = "Size", default)]
    pub size: u64,
    #[serde(rename = "Letters", default)]
    pub letters: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct IsoInfo {
    #[serde(rename = "Path")]
    pub path: String,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Size")]
    pub size: u64,
    #[serde(rename = "ImageFile")]
    pub image_file: String,
    #[serde(rename = "ImageSize")]
    pub image_size: u64,
    #[serde(rename = "NeedsSplit")]
    pub needs_split: bool,
    #[serde(rename = "Editions", default)]
    pub editions: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct LinuxImageInfo {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub format: String,
    pub compressed: bool,
}

#[derive(Clone, Debug)]
pub struct WindowsVersion {
    pub id: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub description: &'static str,
    pub url: &'static str,
    pub dual_arch: bool,
}

#[derive(Clone, Debug)]
pub struct LinuxDistro {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub url: &'static str,
}

#[derive(Clone, Debug)]
pub struct UnattendOptions {
    pub bypass_requirements: bool,
    pub bypass_ms_account: bool,
    pub skip_privacy: bool,
    pub disable_telemetry: bool,
    pub disable_ai_bloat: bool,
    pub remove_bloat_apps: bool,
    pub gaming_performance: bool,
    pub classic_explorer: bool,
    pub copy_app_to_usb: bool,
    pub local_user: String,
}

impl Default for UnattendOptions {
    fn default() -> Self {
        Self {
            bypass_requirements: true,
            bypass_ms_account: true,
            skip_privacy: true,
            disable_telemetry: true,
            disable_ai_bloat: true,
            remove_bloat_apps: true,
            gaming_performance: true,
            classic_explorer: true,
            copy_app_to_usb: true,
            local_user: String::new(),
        }
    }
}

pub fn windows_versions() -> Vec<WindowsVersion> {
    vec![
        WindowsVersion { id: "win11", name: "Windows 11", tag: "Oficial · Debloat", description: "64 bits · UEFI + autounattend.xml", url: "https://www.microsoft.com/software-download/windows11", dual_arch: false },
        WindowsVersion { id: "win10", name: "Windows 10", tag: "Oficial · Debloat", description: "64 / 32 bits · UEFI + autounattend.xml", url: "https://www.microsoft.com/software-download/windows10ISO", dual_arch: false },
        WindowsVersion { id: "win81", name: "Windows 8.1", tag: "Archivo · 64/32b", description: "Liviano · equipos 2013–2016", url: "https://archive.org/search?query=windows+8.1+iso", dual_arch: true },
        WindowsVersion { id: "win8", name: "Windows 8", tag: "Archivo · 64/32b", description: "ISO histórica · equipos antiguos o VM", url: "https://archive.org/search?query=windows+8+iso", dual_arch: true },
        WindowsVersion { id: "win7", name: "Windows 7 SP1", tag: "Archivo · 64/32b", description: "Clásico de escritorio · Legacy/VM", url: "https://archive.org/search?query=windows+7+sp1+iso", dual_arch: true },
        WindowsVersion { id: "winvista", name: "Windows Vista", tag: "Archivo · 64/32b", description: "Aero clásico · colección o VM", url: "https://archive.org/search?query=windows+vista+sp2+iso", dual_arch: true },
        WindowsVersion { id: "winxp", name: "Windows XP SP3", tag: "Retro · 32/64b", description: "Retro gaming y hardware clásico / VM", url: "https://archive.org/search?query=windows+xp+sp3+iso", dual_arch: true },
        WindowsVersion { id: "win98", name: "Windows 98 SE", tag: "Retro · 32b", description: "Juegos DOS/Win9x · hardware retro / VM", url: "https://archive.org/search?query=windows+98+second+edition+iso", dual_arch: false },
        WindowsVersion { id: "win95", name: "Windows 95", tag: "Retro · 32b", description: "Clásico 1995 · preservación y VM", url: "https://archive.org/search?query=windows+95+osr2+iso", dual_arch: false },
    ]
}

pub fn url_for_arch(base: &str, arch: Option<&str>) -> String {
    match arch {
        Some("x64") if base.contains("archive.org/search?query=") => format!("{base}+64+bit"),
        Some("x86") if base.contains("archive.org/search?query=") => format!("{base}+32+bit"),
        _ => base.to_string(),
    }
}

pub fn linux_distros() -> Vec<LinuxDistro> {
    vec![
        LinuxDistro { id: "ubuntu", name: "Ubuntu Desktop", category: "Linux", description: "Estándar y muy compatible · LTS", url: "https://ubuntu.com/download/desktop" },
        LinuxDistro { id: "mint", name: "Linux Mint", category: "Linux", description: "Cinnamon / MATE · ideal viniendo de Windows", url: "https://linuxmint.com/download.php" },
        LinuxDistro { id: "cachyos", name: "CachyOS", category: "Linux", description: "Arch · kernel optimizado para gaming", url: "https://cachyos.org/download/" },
        LinuxDistro { id: "debian", name: "Debian", category: "Linux", description: "Estable, limpia y liviana", url: "https://www.debian.org/download" },
        LinuxDistro { id: "centos", name: "CentOS Stream", category: "Linux", description: "Distribución empresarial RHEL", url: "https://www.centos.org/download/" },
        LinuxDistro { id: "popos", name: "Pop!_OS", category: "Linux", description: "ISO dedicada para GPUs NVIDIA y AMD", url: "https://system76.com/pop/download/" },
        LinuxDistro { id: "fedora", name: "Fedora Workstation", category: "Linux", description: "Moderna y siempre al día", url: "https://fedoraproject.org/workstation/download" },
        LinuxDistro { id: "arch", name: "Arch Linux", category: "Linux", description: "Minimalista y rolling release", url: "https://archlinux.org/download/" },
        LinuxDistro { id: "batocera", name: "Batocera.linux", category: "Retro Gaming", description: "Consola retro · acepta .img.gz directo", url: "https://batocera.org/download" },
        LinuxDistro { id: "recalbox", name: "Recalbox", category: "Retro Gaming", description: "Emulación retro para PC y mini-PC", url: "https://www.recalbox.com/download/" },
    ]
}

pub fn list_usb_drives() -> Result<Vec<UsbDrive>, String> {
    let script = r#"
$disks = @(Get-Disk | Where-Object {
  $_.BusType -eq 'USB' -and -not $_.IsSystem -and -not $_.IsBoot -and $_.OperationalStatus -eq 'Online' -and $_.Size -gt 0
} | ForEach-Object {
  $d = $_
  $letters = @(Get-Partition -DiskNumber $d.Number -ErrorAction SilentlyContinue | Where-Object DriveLetter | ForEach-Object { "$($_.DriveLetter):\" })
  @{ Number=[int]$d.Number; FriendlyName=([string]$d.FriendlyName).Trim(); Size=[long]$d.Size; Letters=$letters }
})
ConvertTo-Json -InputObject $disks -Compress -Depth 3
"#;
    let out = util::run_powershell(script, None)?.require()?;
    if out.is_empty() {
        return Ok(vec![]);
    }
    serde_json::from_str(&out).map_err(|e| e.to_string())
}

pub fn inspect_iso(path: &Path) -> Result<IsoInfo, String> {
    let mut env = HashMap::new();
    env.insert("POSTFORMATEO_ISO".into(), path.to_string_lossy().into_owned());
    let script = r#"
$iso = $env:POSTFORMATEO_ISO
$mounted = $null
try {
  $mounted = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop
  $vol = $mounted | Get-Volume | Select-Object -First 1
  $root = "$($vol.DriveLetter):\"
  $wim = Join-Path $root 'sources\install.wim'
  $esd = Join-Path $root 'sources\install.esd'
  $img = if (Test-Path $wim) { $wim } elseif (Test-Path $esd) { $esd } else { throw 'No se encontró install.wim ni install.esd en la ISO.' }
  $imgInfo = Get-Item $img
  $dismOut = & "$env:SystemRoot\System32\dism.exe" /English /Get-WimInfo "/WimFile:$img" 2>&1
  $editions = @($dismOut | ForEach-Object { if ($_ -match '^\s*Name\s*:\s*(.+)$') { $Matches[1].Trim() } })
  @{ Path=$iso; Name=[System.IO.Path]::GetFileName($iso); Size=[long](Get-Item $iso).Length; ImageFile=[System.IO.Path]::GetFileName($img); ImageSize=[long]$imgInfo.Length; NeedsSplit=([long]$imgInfo.Length -gt 4294967295); Editions=$editions } | ConvertTo-Json -Compress -Depth 3
} finally { if ($mounted) { Dismount-DiskImage -ImagePath $iso -ErrorAction SilentlyContinue | Out-Null } }
"#;
    let out = util::run_powershell(script, Some(&env))?.require()?;
    serde_json::from_str(&out).map_err(|e| e.to_string())
}

pub fn inspect_linux_image(path: &Path) -> Result<LinuxImageInfo, String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".xz") {
        return Err("Descomprimí primero el archivo .xz (por ejemplo con WinRAR) para obtener el .img.".into());
    }
    let compressed = lower.ends_with(".img.gz") || lower.ends_with(".iso.gz") || lower.ends_with(".gz");
    let format = if lower.ends_with(".iso") {
        "ISO híbrida"
    } else if lower.ends_with(".img") {
        "Imagen cruda (.img)"
    } else if compressed {
        "Imagen comprimida (.gz)"
    } else {
        return Err("Formato no compatible. Elegí un archivo .iso, .img o .img.gz.".into());
    };
    let size = fs::metadata(path).map_err(|e| e.to_string())?.len();
    Ok(LinuxImageInfo {
        path: path.to_path_buf(),
        name,
        size,
        format: format.into(),
        compressed,
    })
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn build_autounattend_xml(opts: &UnattendOptions) -> String {
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generado por LapiFormateo -->\n<unattend xmlns=\"urn:schemas-microsoft-com:unattend\">\n");
    if opts.bypass_requirements {
        xml.push_str(r#"  <settings pass="windowsPE">
    <component name="Microsoft-Windows-Setup" processorArchitecture="amd64" publicKeyToken="31bf3856ad364e35" language="neutral" versionScope="nonSxS">
      <RunSynchronous>
        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State"><Order>1</Order><Description>Bypass TPM</Description><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassTPMCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State"><Order>2</Order><Description>Bypass SecureBoot</Description><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassSecureBootCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State"><Order>3</Order><Description>Bypass RAM</Description><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassRAMCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
        <RunSynchronousCommand wcm:action="add" xmlns:wcm="http://schemas.microsoft.com/WMIConfig/2002/State"><Order>4</Order><Description>Bypass CPU</Description><Path>reg add HKLM\SYSTEM\Setup\LabConfig /v BypassCPUCheck /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>
      </RunSynchronous>
    </component>
  </settings>
"#);
    }
    xml.push_str("  <settings pass=\"specialize\">\n    <component name=\"Microsoft-Windows-Deployment\" processorArchitecture=\"amd64\" publicKeyToken=\"31bf3856ad364e35\" language=\"neutral\" versionScope=\"nonSxS\">\n      <RunSynchronous>\n");
    let mut order = 1;
    if opts.bypass_ms_account {
        xml.push_str(&format!(
            "        <RunSynchronousCommand wcm:action=\"add\" xmlns:wcm=\"http://schemas.microsoft.com/WMIConfig/2002/State\"><Order>{order}</Order><Description>BypassNRO</Description><Path>reg add HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\OOBE /v BypassNRO /t REG_DWORD /d 1 /f</Path></RunSynchronousCommand>\n"
        ));
        order += 1;
    }
    if opts.disable_telemetry || opts.disable_ai_bloat || opts.remove_bloat_apps || opts.gaming_performance {
        xml.push_str(&format!(
            "        <RunSynchronousCommand wcm:action=\"add\" xmlns:wcm=\"http://schemas.microsoft.com/WMIConfig/2002/State\"><Order>{order}</Order><Description>LapiFormateo Debloat</Description><Path>{}</Path></RunSynchronousCommand>\n",
            xml_escape(r#"powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "Get-Volume | Where-Object DriveLetter | ForEach-Object { $p = Join-Path ($_.DriveLetter + ':\') 'LapiFormateo\debloat-oobe.ps1'; if (Test-Path $p) { & $p } }""#)
        ));
    }
    xml.push_str("      </RunSynchronous>\n    </component>\n  </settings>\n");

    xml.push_str("  <settings pass=\"oobeSystem\">\n    <component name=\"Microsoft-Windows-Shell-Setup\" processorArchitecture=\"amd64\" publicKeyToken=\"31bf3856ad364e35\" language=\"neutral\" versionScope=\"nonSxS\">\n      <OOBE>\n        <HideEULAPage>true</HideEULAPage>\n        <HideOEMRegistrationScreen>true</HideOEMRegistrationScreen>\n");
    if opts.bypass_ms_account {
        xml.push_str("        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>\n        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>\n");
    }
    if opts.skip_privacy {
        xml.push_str("        <ProtectYourPC>3</ProtectYourPC>\n");
    }
    xml.push_str("      </OOBE>\n");
    let clean_user: String = opts.local_user.trim().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-').take(20).collect();
    // Con cuenta de Microsoft el usuario lo crea Windows.
    if opts.bypass_ms_account && !clean_user.is_empty() {
        xml.push_str(&format!(
            "      <UserAccounts><LocalAccounts><LocalAccount wcm:action=\"add\" xmlns:wcm=\"http://schemas.microsoft.com/WMIConfig/2002/State\"><Name>{0}</Name><DisplayName>{0}</DisplayName><Group>Administrators</Group><Password><Value></Value><PlainText>true</PlainText></Password></LocalAccount></LocalAccounts></UserAccounts>\n",
            xml_escape(&clean_user)
        ));
    }
    if opts.classic_explorer || opts.disable_telemetry || opts.disable_ai_bloat || opts.gaming_performance {
        xml.push_str(&format!(
            "      <FirstLogonCommands><SynchronousCommand wcm:action=\"add\" xmlns:wcm=\"http://schemas.microsoft.com/WMIConfig/2002/State\"><Order>1</Order><Description>LapiFormateo User Tweaks</Description><CommandLine>{}</CommandLine></SynchronousCommand></FirstLogonCommands>\n",
            xml_escape(r#"powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "Get-Volume | Where-Object DriveLetter | ForEach-Object { $p = Join-Path ($_.DriveLetter + ':\') 'LapiFormateo\debloat-user.ps1'; if (Test-Path $p) { & $p } }""#)
        ));
    }
    xml.push_str("    </component>\n  </settings>\n</unattend>\n");
    xml
}

pub fn export_unattend(folder: &Path, opts: &UnattendOptions, log: &dyn Fn(String)) -> Result<PathBuf, String> {
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let xml_path = folder.join("autounattend.xml");
    fs::write(&xml_path, build_autounattend_xml(opts)).map_err(|e| e.to_string())?;
    log(format!("Guardado: {}", xml_path.display()));

    let scripts = folder.join("LapiFormateo");
    fs::create_dir_all(&scripts).map_err(|e| e.to_string())?;

    let mut sys = String::from("$ErrorActionPreference='SilentlyContinue'\nfunction Set-Reg($P,$N,$V){if(-not(Test-Path $P)){New-Item -Path $P -Force|Out-Null};Set-ItemProperty -Path $P -Name $N -Type DWord -Value $V -Force}\n");
    if opts.disable_telemetry {
        sys.push_str("Set-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection' 'AllowTelemetry' 0\nSet-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent' 'DisableWindowsConsumerFeatures' 1\nforeach($s in @('DiagTrack','dmwappushservice','WerSvc','MapsBroker')){Stop-Service $s -Force;Set-Service $s -StartupType Disabled}\n");
    }
    if opts.disable_ai_bloat {
        sys.push_str("Set-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsCopilot' 'TurnOffWindowsCopilot' 1\nSet-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsAI' 'DisableAIDataAnalysis' 1\nSet-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Dsh' 'AllowNewsAndInterests' 0\nSet-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Edge' 'BackgroundModeEnabled' 0\n");
    }
    if opts.gaming_performance {
        sys.push_str("Set-Reg 'HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\GameDVR' 'AllowGameDVR' 0\n$dup=powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61;if($dup -match '([0-9a-fA-F-]{36})'){powercfg /setactive $Matches[1]}\n");
    }
    if opts.remove_bloat_apps {
        sys.push_str("$rm=@('Clipchamp.Clipchamp','Microsoft.BingNews','Microsoft.BingWeather','Microsoft.MicrosoftSolitaireCollection','Microsoft.WindowsFeedbackHub','Microsoft.Todos','Microsoft.OutlookForWindows','Microsoft.YourPhone','Microsoft.WindowsMaps','Microsoft.Copilot','MSTeams','Microsoft.MicrosoftOfficeHub','Microsoft.GetHelp','Microsoft.Getstarted','MicrosoftCorporationII.QuickAssist','Microsoft.BingSearch');Get-AppxProvisionedPackage -Online|Where-Object{$rm -contains $_.DisplayName}|ForEach-Object{Remove-AppxProvisionedPackage -Online -PackageName $_.PackageName|Out-Null}\n");
    }
    fs::write(scripts.join("debloat-oobe.ps1"), sys).map_err(|e| e.to_string())?;

    let mut usr = String::from("$ErrorActionPreference='SilentlyContinue'\nfunction Set-Reg($P,$N,$V){if(-not(Test-Path $P)){New-Item -Path $P -Force|Out-Null};Set-ItemProperty -Path $P -Name $N -Type DWord -Value $V -Force}\n");
    if opts.classic_explorer {
        usr.push_str("Set-Reg 'HKCU:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced' 'HideFileExt' 0\nSet-Reg 'HKCU:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced\\TaskbarDeveloperSettings' 'TaskbarEndTask' 1\nNew-Item -Path 'HKCU:\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\\InprocServer32' -Force|Set-ItemProperty -Name '(default)' -Value ''\n");
    }
    if opts.gaming_performance {
        usr.push_str("Set-Reg 'HKCU:\\SOFTWARE\\Microsoft\\GameBar' 'AutoGameModeEnabled' 1\nSet-Reg 'HKCU:\\System\\GameConfigStore' 'GameDVR_Enabled' 0\n");
    }
    fs::write(scripts.join("debloat-user.ps1"), usr).map_err(|e| e.to_string())?;
    log(format!("Scripts guardados en {}", scripts.display()));

    if opts.copy_app_to_usb {
        if let Ok(exe) = std::env::current_exe() {
            let dst = scripts.join("LapiFormateo.exe");
            if exe != dst {
                let _ = fs::copy(&exe, &dst);
                log(format!("Copiado ejecutable portable: {}", dst.display()));
            }
        }
    }
    Ok(folder.to_path_buf())
}

/// Con autounattend.xml en la raíz, el instalador saltea la pantalla que ofrece el instalador clásico.
/// Desde esta carpeta se aplica igual (specialize y oobeSystem) y esa pantalla aparece.
fn move_answer_file_to_panther(root: &Path) -> Result<(), String> {
    let panther = root.join(r"sources\$OEM$\$$\Panther");
    fs::create_dir_all(&panther).map_err(|e| e.to_string())?;
    fs::rename(root.join("autounattend.xml"), panther.join("unattend.xml")).map_err(|e| e.to_string())
}

pub fn create_windows_usb(disk_number: i32, iso: &IsoInfo, opts: &UnattendOptions, log: &dyn Fn(String)) -> Result<String, String> {
    if !util::is_admin() {
        return Err("Crear un USB booteable requiere permisos de administrador.".into());
    }
    let dual = iso.needs_split && iso.image_file.eq_ignore_ascii_case("install.esd");
    let mut env = HashMap::new();
    env.insert("POSTFORMATEO_DISK".into(), disk_number.to_string());
    env.insert("POSTFORMATEO_DUAL".into(), if dual { "1" } else { "0" }.into());
    log(format!("Formateando USB #{disk_number} (GPT UEFI)…"));
    let fmt_out = util::run_powershell(r#"
$num = [int]$env:POSTFORMATEO_DISK
$dual = $env:POSTFORMATEO_DUAL -eq '1'
$disk = Get-Disk -Number $num -ErrorAction Stop
if ($disk.BusType -ne 'USB' -or $disk.IsSystem -or $disk.IsBoot) { throw 'Seguridad: el disco elegido no es un USB extraíble.' }
Clear-Disk -Number $num -RemoveData -RemoveOEM -Confirm:$false
# Los pendrives removibles quedan en MBR tras Clear-Disk y ahi Initialize-Disk falla: se convierten con diskpart.
$style = (Get-Disk -Number $num).PartitionStyle
if ($style -eq 'RAW') {
  Initialize-Disk -Number $num -PartitionStyle GPT
} elseif ($style -ne 'GPT') {
  "select disk $num", 'clean', 'convert gpt' | & "$env:SystemRoot\System32\diskpart.exe" | Out-Null
  Update-Disk -Number $num -ErrorAction SilentlyContinue
}
if ((Get-Disk -Number $num).PartitionStyle -ne 'GPT') { throw 'No se pudo preparar el pendrive en formato GPT.' }
if ($dual) {
  $b = New-Partition -DiskNumber $num -Size 1GB -AssignDriveLetter
  Format-Volume -Partition $b -FileSystem FAT32 -NewFileSystemLabel 'WIN_EFI' -Confirm:$false | Out-Null
  $d = New-Partition -DiskNumber $num -UseMaximumSize -AssignDriveLetter
  Format-Volume -Partition $d -FileSystem NTFS -NewFileSystemLabel 'WINDOWS11' -Confirm:$false | Out-Null
  @{ Boot="$($b.DriveLetter):\"; Data="$($d.DriveLetter):\" } | ConvertTo-Json -Compress
} else {
  $p = New-Partition -DiskNumber $num -UseMaximumSize -AssignDriveLetter
  Format-Volume -Partition $p -FileSystem FAT32 -NewFileSystemLabel 'WINDOWS11' -Confirm:$false | Out-Null
  @{ Boot="$($p.DriveLetter):\"; Data="$($p.DriveLetter):\" } | ConvertTo-Json -Compress
}
"#, Some(&env))?.require()?;
    let fmt: serde_json::Value = serde_json::from_str(&fmt_out).map_err(|e| e.to_string())?;
    let boot_root = fmt["Boot"].as_str().unwrap().to_string();
    let data_root = fmt["Data"].as_str().unwrap().to_string();

    log("Copiando archivos de Windows desde la ISO al USB (puede demorar varios minutos)…".into());
    env.insert("POSTFORMATEO_ISO".into(), iso.path.clone());
    env.insert("POSTFORMATEO_BOOT".into(), boot_root.clone());
    env.insert("POSTFORMATEO_DATA".into(), data_root.clone());
    env.insert("POSTFORMATEO_SPLIT".into(), if iso.needs_split && !dual { "1" } else { "0" }.into());
    let copy_out = util::run_powershell(r#"
$iso=$env:POSTFORMATEO_ISO; $bootRoot=$env:POSTFORMATEO_BOOT; $dataRoot=$env:POSTFORMATEO_DATA; $split=$env:POSTFORMATEO_SPLIT -eq '1'; $dual=$env:POSTFORMATEO_DUAL -eq '1'
$m=$null
try {
  $m = Mount-DiskImage -ImagePath $iso -PassThru -ErrorAction Stop
  $src = "$(($m | Get-Volume | Select-Object -First 1).DriveLetter):\"
  if ($dual) {
    foreach($s in @('boot','efi')){ if(Test-Path (Join-Path $src $s)){ & robocopy.exe (Join-Path $src $s) (Join-Path $bootRoot $s) /E /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null } }
    New-Item -Path (Join-Path $bootRoot 'sources') -ItemType Directory -Force | Out-Null
    Copy-Item (Join-Path $src 'sources\boot.wim') (Join-Path $bootRoot 'sources\boot.wim') -Force
    & robocopy.exe $src $dataRoot /E /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
  } elseif ($split) {
    & robocopy.exe $src $dataRoot /E /XF 'install.wim' /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
    & "$env:SystemRoot\System32\dism.exe" /Split-Image "/ImageFile:$(Join-Path $src 'sources\install.wim')" "/SWMFile:$(Join-Path $dataRoot 'sources\install.swm')" /FileSize:3800
    if ($LASTEXITCODE -ne 0) { throw 'DISM Split-Image falló.' }
  } else {
    & robocopy.exe $src $dataRoot /E /R:1 /W:1 /NFL /NDL /NJH /NJS | Out-Null
  }
  Write-Output 'Archivos de Windows copiados.'
} finally { if($m){ Dismount-DiskImage -ImagePath $iso -ErrorAction SilentlyContinue | Out-Null } }
"#, Some(&env))?.require()?;
    log(copy_out);
    export_unattend(Path::new(&data_root), opts, log)?;
    if !opts.bypass_requirements {
        move_answer_file_to_panther(Path::new(&data_root))?;
        log("Se puede usar el instalador clásico («Versión anterior de configuración»).".into());
    } else if dual && boot_root != data_root {
        let _ = fs::write(Path::new(&boot_root).join("autounattend.xml"), build_autounattend_xml(opts));
    }
    log("¡USB booteable con Windows personalizado listo!".into());
    Ok(data_root)
}

pub fn flash_raw_usb(disk_number: i32, img: &LinuxImageInfo, log: &dyn Fn(String), cancel: &AtomicBool) -> Result<String, String> {
    if !util::is_admin() {
        return Err("Grabar una imagen Linux/Retro requiere permisos de administrador.".into());
    }
    let drives = list_usb_drives()?;
    let target = drives
        .into_iter()
        .find(|d| d.number == disk_number)
        .ok_or("El disco USB elegido ya no está disponible o no es extraíble.")?;
    if !img.compressed && img.size > target.size {
        return Err("La imagen supera la capacidad del pendrive USB.".into());
    }

    let mut env = HashMap::new();
    env.insert("POSTFORMATEO_DISK".into(), disk_number.to_string());
    log(format!("Limpiando particiones del USB #{} ({})…", target.number, target.friendly_name));
    util::run_powershell(r#"
$num = [int]$env:POSTFORMATEO_DISK
$disk = Get-Disk -Number $num -ErrorAction Stop
if ($disk.BusType -ne 'USB' -or $disk.IsSystem -or $disk.IsBoot) { throw 'Seguridad: disco no USB.' }
Get-Partition -DiskNumber $num -ErrorAction SilentlyContinue | Where-Object DriveLetter | ForEach-Object { Remove-PartitionAccessPath -InputObject $_ -AccessPath "$($_.DriveLetter):\" -ErrorAction SilentlyContinue }
Clear-Disk -Number $num -RemoveData -RemoveOEM -Confirm:$false -ErrorAction SilentlyContinue
"#, Some(&env))?.require()?;

    log(format!("Grabando {} en modo DD sobre \\\\.\\PhysicalDrive{disk_number}…", img.name));
    let raw_in = File::open(&img.path).map_err(|e| e.to_string())?;
    let mut reader: Box<dyn Read> = if img.compressed {
        Box::new(GzDecoder::new(raw_in))
    } else {
        Box::new(raw_in)
    };
    const FILE_FLAG_WRITE_THROUGH: u32 = 0x8000_0000;
    let mut usb = OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_WRITE_THROUGH)
        .open(format!(r"\\.\PhysicalDrive{disk_number}"))
        .map_err(|e| format!("No se pudo abrir PhysicalDrive{disk_number}: {e}"))?;

    const BLOCK: usize = 1024 * 1024;
    const SECTOR: usize = 4096;
    let mut buf = vec![0u8; BLOCK];
    let mut written = 0u64;
    let mut next_report = 256u64 * 1024 * 1024;

    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Grabación cancelada.".into());
        }
        let mut filled = 0;
        while filled < BLOCK {
            let n = reader.read(&mut buf[filled..]).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        if filled == 0 {
            break;
        }
        let mut to_write = filled;
        if to_write % SECTOR != 0 {
            let padded = ((to_write / SECTOR) + 1) * SECTOR;
            buf[to_write..padded].fill(0);
            to_write = padded;
        }
        usb.write_all(&buf[..to_write]).map_err(|e| e.to_string())?;
        written += filled as u64;
        if written >= next_report {
            log(format!("Grabado: {} MB…", written / (1024 * 1024)));
            next_report += 256 * 1024 * 1024;
        }
    }
    usb.flush().map_err(|e| e.to_string())?;
    drop(usb);
    let _ = util::run_powershell(&format!("Update-Disk -Number {disk_number} -ErrorAction SilentlyContinue"), None);
    log(format!("¡USB booteable grabado! ({} MB escritos en {}).", written / (1024 * 1024), target.friendly_name));
    Ok(target.friendly_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_and_linux_catalogs_are_valid() {
        let wins = windows_versions();
        assert!(wins.len() >= 9);
        for w in &wins {
            assert!(w.url.starts_with("https://"), "URL inválida: {}", w.url);
        }
        assert!(url_for_arch("https://archive.org/search?query=windows+7+sp1+iso", Some("x64")).ends_with("+64+bit"));
        assert!(url_for_arch("https://archive.org/search?query=windows+7+sp1+iso", Some("x86")).ends_with("+32+bit"));

        let distros = linux_distros();
        assert!(distros.len() >= 10);
        for d in &distros {
            assert!(d.url.starts_with("https://"), "URL inválida: {}", d.url);
        }
    }

    #[test]
    fn export_unattend_generates_xml_and_scripts() {
        let dir = std::env::temp_dir().join(format!("lapi-unattend-test-{}", uuid::Uuid::new_v4().simple()));
        let opts = UnattendOptions {
            local_user: "Gonza".into(),
            ..UnattendOptions::default()
        };
        let out_dir = export_unattend(&dir, &opts, &|_| {}).unwrap();
        let xml_path = out_dir.join("autounattend.xml");
        assert!(xml_path.exists());
        let xml = fs::read_to_string(&xml_path).unwrap();
        assert!(xml.contains("<unattend"));
        assert!(xml.contains("BypassTPMCheck"));
        assert!(xml.contains("BypassNRO"));
        assert!(xml.contains("<Name>Gonza</Name>"));
        assert!(out_dir.join(r"LapiFormateo\debloat-oobe.ps1").exists());
        assert!(out_dir.join(r"LapiFormateo\debloat-user.ps1").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn answer_file_moves_to_panther_when_hardware_checks_stay_on() {
        let dir = std::env::temp_dir().join(format!("lapi-panther-test-{}", uuid::Uuid::new_v4().simple()));
        let opts = UnattendOptions { bypass_requirements: false, ..UnattendOptions::default() };
        export_unattend(&dir, &opts, &|_| {}).unwrap();
        move_answer_file_to_panther(&dir).unwrap();
        assert!(!dir.join("autounattend.xml").exists());
        let xml = fs::read_to_string(dir.join(r"sources\$OEM$\$$\Panther\unattend.xml")).unwrap();
        assert!(xml.contains("BypassNRO"));
        assert!(!xml.contains("windowsPE"));
        let ms = build_autounattend_xml(&UnattendOptions { bypass_ms_account: false, local_user: "Lapi".into(), ..UnattendOptions::default() });
        assert!(!ms.contains("LocalAccount") && !ms.contains("HideOnlineAccountScreens") && !ms.contains("BypassNRO"));
        let _ = fs::remove_dir_all(&dir);
    }
}
