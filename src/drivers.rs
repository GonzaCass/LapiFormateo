use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::AtomicBool;

use serde::Deserialize;

use crate::discovery::HardwareInfo;
use crate::downloads;
use crate::util;

pub const ASUS_PAGE: &str = "https://www.asus.com/supportonly/tuf%20gaming%20x870-plus%20wifi/helpdesk_download/";
const ASUS_API: &str = "https://www.asus.com/support/webapi/ProductV2/GetPDDrivers?website=global&model=tuf-gaming-x870-plus-wifi&pdhashedid=fkrvv73vtyphixvo&pdid=29156&cpu=&osid=52&siteID=www&sitelang=";

#[derive(Clone, Debug)]
pub struct AsusDriver {
    pub id: String,
    pub category: String,
    pub name: String,
    pub version: String,
    pub date: String,
    pub match_text: String,
    pub url: String,
    pub filename: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DriverUpdate {
    #[serde(rename = "Id", default)]
    pub id: String,
    #[serde(rename = "Revision", default)]
    pub revision: i32,
    #[serde(rename = "Name", default)]
    pub name: String,
    #[serde(rename = "Class", default)]
    pub class: String,
    #[serde(rename = "Provider", default)]
    pub provider: String,
    #[serde(rename = "HardwareId", default)]
    pub hardware_id: String,
    #[serde(rename = "Downloaded", default)]
    pub downloaded: bool,
}

pub fn fetch_asus_drivers(hw: &HardwareInfo) -> Result<Vec<AsusDriver>, String> {
    if !hw.asus_supported {
        return Ok(vec![]);
    }
    let client = downloads::http_client()?;
    let json: serde_json::Value = client
        .get(ASUS_API)
        .send()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    let cats = ["LAN", "Wireless", "Chipset", "Audio", "VGA Drivers", "USB", "Bluetooth"];
    let mediatek = hw.devices.iter().any(|d| d.id.to_ascii_uppercase().starts_with(r"PCI\VEN_14C3") || d.name.to_ascii_lowercase().contains("mediatek"));
    let realtek_wifi = hw.devices.iter().any(|d| d.id.to_ascii_uppercase().starts_with(r"PCI\VEN_10EC&DEV_8922") || d.name.to_ascii_lowercase().contains("rtl8922"));
    let lan = hw.devices.iter().any(|d| d.id.to_ascii_uppercase().starts_with(r"PCI\VEN_10EC&DEV_8125"));
    let amd_gpu = hw.devices.iter().any(|d| d.class == "Display" && d.id.to_ascii_uppercase().starts_with(r"PCI\VEN_1002"));

    let mut out = Vec::new();
    let Some(objs) = json["Result"]["Obj"].as_array() else {
        return Ok(out);
    };
    for section in objs {
        let cat = section["Name"].as_str().unwrap_or("");
        if !cats.contains(&cat) {
            continue;
        }
        let mut seen = HashSet::new();
        let Some(files) = section["Files"].as_array() else { continue };
        for f in files {
            let name = f["Title"].as_str().unwrap_or("").to_string();
            let sha = f["sha256"].as_str().unwrap_or("").to_string();
            let version = f["Version"].as_str().unwrap_or("").to_string();
            let date = f["ReleaseDate"].as_str().unwrap_or("").to_string();
            let url = f["DownloadUrl"]["Global"].as_str().unwrap_or("").to_string();
            if sha.len() != 64 || !url.ends_with(".zip") {
                continue;
            }
            if cat == "Chipset" && !name.to_ascii_lowercase().contains("chipset") {
                continue;
            }
            let variant = if matches!(cat, "Wireless" | "Bluetooth" | "USB") {
                name.split_whitespace().next().unwrap_or(cat).to_ascii_lowercase()
            } else {
                cat.to_ascii_lowercase()
            };
            if !seen.insert(variant.clone()) {
                continue;
            }
            let match_text = match cat {
                "Wireless" | "Bluetooth" if variant == "mediatek" && mediatek => "MediaTek detectado",
                "Wireless" | "Bluetooth" if variant == "realtek" && realtek_wifi => "Realtek RTL8922 detectado",
                "Wireless" | "Bluetooth" => "Variante sin confirmar",
                "LAN" if lan => "Realtek RTL8125 detectado",
                "VGA Drivers" if amd_gpu => "Gráficos AMD detectados",
                "VGA Drivers" | "USB" => "Confirmá el dispositivo",
                _ => "Catálogo de la placa",
            };
            let filename = url.rsplit('/').next().unwrap_or("driver.zip").to_string();
            out.push(AsusDriver {
                id: format!("{cat}/{filename}"),
                category: cat.into(),
                name,
                version,
                date,
                match_text: match_text.into(),
                url,
                filename,
                sha256: sha,
            });
        }
    }
    Ok(out)
}

pub fn download_asus(selected: &[AsusDriver], folder: &Path, log: &dyn Fn(String), cancel: &AtomicBool) -> usize {
    let mut errors = 0;
    let out_dir = folder.join("ASUS-X870-PLUS-WIFI");
    for d in selected {
        log(format!("ASUS · {}", d.name));
        if let Err(e) = downloads::download_file(&d.url, &out_dir, &d.filename, Some(&d.sha256), log, cancel) {
            errors += 1;
            log(format!("{} — {e}", d.name));
        }
    }
    errors
}

pub fn scan_windows_update() -> Result<Vec<DriverUpdate>, String> {
    let script = r#"
$session = New-Object -ComObject Microsoft.Update.Session
$session.ClientApplicationID = 'LapiFormateo'
$found = $session.CreateUpdateSearcher().Search("IsInstalled=0 and IsHidden=0 and Type='Driver'")
$items = @(foreach ($entry in $found.Updates) {
  if ($entry.DriverClass -eq 'Firmware' -or $entry.Title -match '\b(firmware|UEFI|BIOS)\b') { continue }
  @{ Id=$entry.Identity.UpdateID; Revision=[int]$entry.Identity.RevisionNumber; Name=$entry.Title; Class=[string]$entry.DriverClass; Provider=[string]$entry.DriverProvider; HardwareId=[string]$entry.DriverHardwareID; Downloaded=[bool]$entry.IsDownloaded }
})
ConvertTo-Json -InputObject $items -Compress
"#;
    let out = util::run_powershell(script, None)?.require()?;
    if out.is_empty() {
        return Ok(vec![]);
    }
    serde_json::from_str(&out).map_err(|e| format!("Error leyendo Windows Update: {e}"))
}

pub fn apply_windows_updates(selected: &[DriverUpdate], install: bool, log: &dyn Fn(String)) -> Result<usize, String> {
    if !util::is_admin() {
        return Err("Abrí LapiFormateo como administrador para instalar controladores desde Windows Update.".into());
    }
    let payload: Vec<serde_json::Value> = selected
        .iter()
        .map(|u| serde_json::json!({ "Id": u.id, "Revision": u.revision, "Name": u.name }))
        .collect();
    let mut env = HashMap::new();
    env.insert("POSTFORMATEO_UPDATES".into(), serde_json::to_string(&payload).unwrap());
    env.insert("POSTFORMATEO_INSTALL".into(), if install { "1" } else { "0" }.into());
    let script = r#"
$session = New-Object -ComObject Microsoft.Update.Session
$found = $session.CreateUpdateSearcher().Search("IsInstalled=0 and IsHidden=0 and Type='Driver'")
$selected = ConvertFrom-Json $env:POSTFORMATEO_UPDATES
$errors = 0
foreach ($wanted in $selected) {
  try {
    $entry = $found.Updates | Where-Object { $_.Identity.UpdateID -eq $wanted.Id -and $_.Identity.RevisionNumber -eq $wanted.Revision } | Select-Object -First 1
    if (-not $entry) { throw 'Ya no está disponible.' }
    if (-not $entry.EulaAccepted) { $entry.AcceptEula() }
    $col = New-Object -ComObject Microsoft.Update.UpdateColl
    [void]$col.Add($entry)
    if (-not $entry.IsDownloaded) {
      $dl = $session.CreateUpdateDownloader(); $dl.Updates = $col; $r = $dl.Download()
      if ($r.ResultCode -ne 2) { throw "Descarga fallida ($($r.ResultCode))" }
    }
    if ($env:POSTFORMATEO_INSTALL -eq '1') {
      $inst = $session.CreateUpdateInstaller(); $inst.Updates = $col; $r = $inst.Install()
      if ($r.ResultCode -ne 2) { throw "Instalación fallida ($($r.ResultCode))" }
      Write-Output "$($entry.Title): instalado."
    } else { Write-Output "$($entry.Title): descargado a caché." }
  } catch { Write-Output "$($wanted.Name): $($_.Exception.Message)"; $errors++ }
}
exit ([Math]::Min($errors, 125))
"#;
    let res = util::run_powershell(script, Some(&env))?;
    log(res.details());
    Ok(res.code.max(0) as usize)
}

pub fn export_drivers(base_dir: &Path, log: &dyn Fn(String)) -> Result<String, String> {
    if !util::is_admin() {
        return Err("PnPUtil necesita permisos de administrador.".into());
    }
    let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
    let folder = base_dir.join(format!("Drivers-{stamp}"));
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let pnp = format!("{}\\System32\\pnputil.exe", std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()));
    let folder_s = folder.to_string_lossy().into_owned();
    let out = util::run_cmd(&pnp, &["/export-driver", "*", &folder_s], None)?.require()?;
    log(out);
    log(format!("Drivers exportados en {}", folder.display()));
    Ok(folder_s)
}

pub fn import_drivers(folder: &Path, log: &dyn Fn(String)) -> Result<(), String> {
    if !util::is_admin() {
        return Err("PnPUtil necesita permisos de administrador.".into());
    }
    let pattern = folder.join("*.inf").to_string_lossy().into_owned();
    let pnp = format!("{}\\System32\\pnputil.exe", std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()));
    let res = util::run_cmd(&pnp, &["/add-driver", &pattern, "/subdirs", "/install"], None)?;
    log(res.details());
    if res.code == 0 || res.code == 1641 || res.code == 3010 {
        Ok(())
    } else {
        Err(format!("PnPUtil devolvió código {}", res.code))
    }
}
