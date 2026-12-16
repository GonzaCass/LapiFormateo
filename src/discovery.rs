use std::collections::HashMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use windows_sys::core::GUID;

use crate::util;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiskVolume {
    pub root: String,
    pub label: String,
    pub free: u64,
    pub size: u64,
    pub separate: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub manufacturer: String,
    pub board: String,
    pub os: String,
    pub build: u32,
    pub cpu: String,
    pub gpus: Vec<String>,
    pub memory: u64,
    pub volumes: Vec<DiskVolume>,
    pub suggested_backup: Option<String>,
    pub asus_supported: bool,
    pub devices: Vec<PnpDevice>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PnpDevice {
    #[serde(rename = "Name", default)]
    pub name: String,
    #[serde(rename = "Class", default)]
    pub class: String,
    #[serde(rename = "Id", default)]
    pub id: String,
}

#[derive(Deserialize)]
struct RawSystem {
    #[serde(rename = "Manufacturer", default)]
    manufacturer: String,
    #[serde(rename = "Board", default)]
    board: String,
    #[serde(rename = "Os", default)]
    os: String,
    #[serde(rename = "Build", default)]
    build: u32,
    #[serde(rename = "Cpu", default)]
    cpu: String,
    #[serde(rename = "Gpus", default)]
    gpus: Vec<String>,
    #[serde(rename = "Memory", default)]
    memory: u64,
    #[serde(rename = "Partitions", default)]
    partitions: HashMap<String, i32>,
    #[serde(rename = "Volumes", default)]
    volumes: Vec<RawVolume>,
    #[serde(rename = "Devices", default)]
    devices: Vec<PnpDevice>,
}

#[derive(Deserialize)]
struct RawVolume {
    #[serde(rename = "Root", default)]
    root: String,
    #[serde(rename = "Label", default)]
    label: String,
    #[serde(rename = "Free", default)]
    free: u64,
    #[serde(rename = "Size", default)]
    size: u64,
}

pub fn detect_hardware() -> Result<HardwareInfo, String> {
    let script = r#"
$b = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$c = Get-CimInstance Win32_ComputerSystem
$o = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$gpu = @(Get-CimInstance Win32_VideoController | Where-Object Name | Select-Object -ExpandProperty Name -Unique)
$p = @{}
Get-Partition -ErrorAction SilentlyContinue | Where-Object DriveLetter | ForEach-Object { $p[[string]$_.DriveLetter] = [int]$_.DiskNumber }
$mem = (Get-CimInstance Win32_PhysicalMemory | Measure-Object Capacity -Sum).Sum
if (-not $mem) { $mem = $c.TotalPhysicalMemory }
$vols = @(Get-CimInstance Win32_LogicalDisk | Where-Object { $_.DriveType -in 2,3 -and $_.Size -gt 0 } | ForEach-Object {
  @{ Root = "$($_.DeviceID)\"; Label = [string]$_.VolumeName; Free = [long]$_.FreeSpace; Size = [long]$_.Size }
})
$devs = @(Get-CimInstance Win32_PnPEntity | Where-Object { $_.Present -and $_.DeviceID -match '^(PCI|USB|HDAUDIO)\\' } | ForEach-Object {
  @{ Name = [string]$_.Name; Class = [string]$_.PNPClass; Id = [string]$_.DeviceID }
})
@{
  Manufacturer = [string]$b.Manufacturer
  Board = ([string]$b.Product).Trim()
  Os = ([string]$o.Caption -replace '^Microsoft ','')
  Build = [int]$o.BuildNumber
  Cpu = ([string]$cpu.Name).Trim()
  Gpus = $gpu
  Memory = [long]$mem
  Partitions = $p
  Volumes = $vols
  Devices = $devs
} | ConvertTo-Json -Compress -Depth 4
"#;
    let out = util::run_powershell(script, None)?.require()?;
    let raw: RawSystem =
        serde_json::from_str(&out).map_err(|e| format!("Error leyendo inventario: {e}"))?;

    let sys_root = util::system_drive_root();
    let sys_letter = &sys_root[..1];
    let sys_disk = raw.partitions.get(sys_letter).copied();

    let volumes: Vec<DiskVolume> = raw
        .volumes
        .into_iter()
        .map(|v| {
            let letter = v.root.chars().next().map(|c| c.to_string()).unwrap_or_default();
            let disk = raw.partitions.get(&letter).copied();
            let separate = if v.root.eq_ignore_ascii_case(&sys_root) {
                Some(false)
            } else if let (Some(d), Some(sd)) = (disk, sys_disk) {
                Some(d != sd)
            } else {
                None
            };
            DiskVolume {
                root: v.root,
                label: v.label,
                free: v.free,
                size: v.size,
                separate,
            }
        })
        .collect();

    let suggested_backup = volumes
        .iter()
        .filter(|v| v.separate == Some(true))
        .max_by_key(|v| v.free)
        .map(|v| format!("{}PostFormateo\\Respaldos", v.root));

    let asus_supported = raw.board.eq_ignore_ascii_case("TUF GAMING X870-PLUS WIFI")
        && raw.manufacturer.to_ascii_uppercase().contains("ASUS")
        && raw.build >= 22000;

    Ok(HardwareInfo {
        manufacturer: raw.manufacturer,
        board: raw.board,
        os: raw.os,
        build: raw.build,
        cpu: raw.cpu,
        gpus: raw.gpus,
        memory: raw.memory,
        volumes,
        suggested_backup,
        asus_supported,
        devices: raw.devices,
    })
}

pub struct UserFolderDef {
    pub key: &'static str,
    pub label: &'static str,
    pub subfolder: &'static str,
    pub guid: GUID,
}

pub fn user_folder_defs() -> Vec<UserFolderDef> {
    vec![
        UserFolderDef {
            key: "desktop",
            label: "Escritorio",
            subfolder: "Escritorio",
            guid: GUID::from_u128(0xB4BFCC3A_DB2C_424C_B029_7FE99A87C641),
        },
        UserFolderDef {
            key: "downloads",
            label: "Descargas",
            subfolder: "Descargas",
            guid: GUID::from_u128(0x374DE290_123F_4565_9164_39C4925E467B),
        },
        UserFolderDef {
            key: "documents",
            label: "Documentos",
            subfolder: "Documentos",
            guid: GUID::from_u128(0xFDD39AD0_238F_46AF_ADB4_6C85480369C7),
        },
        UserFolderDef {
            key: "pictures",
            label: "Imágenes",
            subfolder: "Imágenes",
            guid: GUID::from_u128(0x33E28130_4E1E_4676_835A_98395C3BC3BB),
        },
        UserFolderDef {
            key: "music",
            label: "Música",
            subfolder: "Música",
            guid: GUID::from_u128(0x4BD8D571_6D19_48D3_BE97_422220080E43),
        },
        UserFolderDef {
            key: "videos",
            label: "Vídeos",
            subfolder: "Vídeos",
            guid: GUID::from_u128(0x18989B1D_99B5_455B_841C_AB7C74E4DDFC),
        },
    ]
}

pub fn documents_dir() -> PathBuf {
    util::known_folder_path(&GUID::from_u128(0xFDD39AD0_238F_46AF_ADB4_6C85480369C7))
        .unwrap_or_else(|_| util::user_home().join("Documents"))
}

pub fn saved_games_dir() -> PathBuf {
    util::known_folder_path(&GUID::from_u128(0x4C5C32FF_BB9D_43B0_B5B4_2D72E54EAAA4))
        .unwrap_or_else(|_| util::user_home().join("Saved Games"))
}

pub fn uses_onedrive(path: &PathBuf) -> bool {
    let s = path.to_string_lossy().to_ascii_lowercase();
    s.contains("\\onedrive\\") || s.contains("\\onedrive - ")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserFolderState {
    pub key: String,
    pub label: String,
    pub subfolder: String,
    pub current: PathBuf,
    pub drive: String,
    pub on_system_drive: bool,
    pub cloud: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserFoldersSummary {
    pub system_drive: String,
    pub layout: String,
    pub separate_count: usize,
    pub system_count: usize,
    pub cloud_count: usize,
    pub separate_drives: Vec<String>,
    pub primary_separate_drive: Option<String>,
    pub suggested_backup_on_folders_drive: Option<String>,
}

pub fn drive_root_of(path: &std::path::Path) -> String {
    let s = path.to_string_lossy();
    let bytes = s.as_bytes();
    if bytes.len() >= 2 && bytes[1] == b':' && bytes[0].is_ascii_alphabetic() {
        format!("{}:\\", (bytes[0] as char).to_ascii_uppercase())
    } else {
        String::new()
    }
}

pub fn summarize_user_folders(folders: &[UserFolderState], system_root: &str) -> UserFoldersSummary {
    let sys_norm = drive_root_of(std::path::Path::new(system_root));
    let mut separate_count = 0usize;
    let mut system_count = 0usize;
    let mut cloud_count = 0usize;
    let mut drive_counts: HashMap<String, usize> = HashMap::new();

    for f in folders {
        if f.cloud {
            cloud_count += 1;
        }
        if f.on_system_drive || f.drive.is_empty() {
            system_count += 1;
        } else {
            separate_count += 1;
            *drive_counts.entry(f.drive.clone()).or_insert(0) += 1;
        }
    }

    let mut separate_drives: Vec<String> = drive_counts.keys().cloned().collect();
    separate_drives.sort();

    let primary_separate_drive = drive_counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(d, _)| d);

    let suggested_backup_on_folders_drive = primary_separate_drive
        .as_ref()
        .map(|d| format!("{d}PostFormateo\\Respaldos"));

    let layout = if separate_count > 0 && system_count == 0 {
        "all_separate"
    } else if separate_count > 0 {
        "partial_separate"
    } else {
        "all_system"
    }
    .to_string();

    UserFoldersSummary {
        system_drive: sys_norm,
        layout,
        separate_count,
        system_count,
        cloud_count,
        separate_drives,
        primary_separate_drive,
        suggested_backup_on_folders_drive,
    }
}

pub fn inspect_user_folders() -> Vec<UserFolderState> {
    let sys_root = drive_root_of(std::path::Path::new(&util::system_drive_root()));
    user_folder_defs()
        .into_iter()
        .map(|d| {
            let current = util::known_folder_path(&d.guid).unwrap_or_default();
            let cloud = uses_onedrive(&current);
            let drive = drive_root_of(&current);
            let on_system_drive = drive.is_empty() || drive.eq_ignore_ascii_case(&sys_root);
            UserFolderState {
                key: d.key.into(),
                label: d.label.into(),
                subfolder: d.subfolder.into(),
                current,
                drive,
                on_system_drive,
                cloud,
            }
        })
        .collect()
}

pub fn move_user_folders(
    keys: &[String],
    base_dir: &PathBuf,
    log: &dyn Fn(String),
    cancel: &std::sync::atomic::AtomicBool,
) -> usize {
    let defs = user_folder_defs();
    let sys_root = util::system_drive_root();
    let mut errors = 0;
    for key in keys {
        let Some(def) = defs.iter().find(|d| d.key == key) else { continue };
        let Ok(before) = util::known_folder_path(&def.guid) else {
            errors += 1;
            continue;
        };
        if uses_onedrive(&before) {
            errors += 1;
            log(format!("{} — administrada por OneDrive, omitida.", def.label));
            continue;
        }
        let after = base_dir.join(def.subfolder);
        if after.to_string_lossy().to_ascii_lowercase().starts_with(&sys_root.to_ascii_lowercase()) {
            errors += 1;
            log(format!("{} — elegí otra unidad fija distinta de Windows.", def.label));
            continue;
        }
        if let Err(e) = std::fs::create_dir_all(&after) {
            errors += 1;
            log(format!("{} — {e}", def.label));
            continue;
        }
        let mut copy_errs = 0usize;
        if before.exists() {
            let mut stack = vec![before.clone()];
            while let Some(dir) = stack.pop() {
                if let Ok(rd) = std::fs::read_dir(&dir) {
                    for entry in rd.flatten() {
                        let p = entry.path();
                        if util::is_reparse_point(&p) { continue; }
                        let Ok(rel) = p.strip_prefix(&before) else { continue };
                        let dst = after.join(rel);
                        if p.is_dir() {
                            let _ = std::fs::create_dir_all(&dst);
                            stack.push(p);
                        } else if !dst.exists() {
                            if let Err(e) = util::copy_verified(&p, &dst, None, None, cancel) {
                                copy_errs += 1;
                                log(format!("{} — {e}", p.display()));
                            }
                        }
                    }
                }
            }
        }
        if copy_errs > 0 {
            errors += 1;
            log(format!("{} — quedaron archivos sin copiar, se conserva la ruta actual.", def.label));
            continue;
        }
        match util::set_known_folder_path(&def.guid, &after) {
            Ok(()) => log(format!("{} → {}", def.label, after.display())),
            Err(e) => {
                errors += 1;
                log(format!("{} — {e}", def.label));
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_folder(key: &str, path: &str, sys_root: &str) -> UserFolderState {
        let p = PathBuf::from(path);
        let drive = drive_root_of(&p);
        let on_system_drive = drive.is_empty() || drive.eq_ignore_ascii_case(sys_root);
        UserFolderState {
            key: key.into(),
            label: key.into(),
            subfolder: key.into(),
            cloud: uses_onedrive(&p),
            current: p,
            drive,
            on_system_drive,
        }
    }

    #[test]
    fn summary_all_separate_drive() {
        let folders = vec![
            mk_folder("desktop", r"E:\Desktop", r"C:\"),
            mk_folder("downloads", r"E:\Downloads", r"C:\"),
            mk_folder("documents", r"E:\Documents", r"C:\"),
        ];
        let s = summarize_user_folders(&folders, r"C:\");
        assert_eq!(s.layout, "all_separate");
        assert_eq!(s.separate_count, 3);
        assert_eq!(s.system_count, 0);
        assert_eq!(s.primary_separate_drive.as_deref(), Some(r"E:\"));
        assert_eq!(
            s.suggested_backup_on_folders_drive.as_deref(),
            Some(r"E:\PostFormateo\Respaldos")
        );
    }

    #[test]
    fn summary_partial_separate_and_onedrive() {
        let folders = vec![
            mk_folder("desktop", r"C:\Users\gonza\OneDrive\Desktop", r"C:\"),
            mk_folder("downloads", r"D:\Descargas", r"C:\"),
            mk_folder("documents", r"D:\Documentos", r"C:\"),
            mk_folder("videos", r"C:\Users\gonza\Videos", r"C:\"),
        ];
        let s = summarize_user_folders(&folders, r"C:\");
        assert_eq!(s.layout, "partial_separate");
        assert_eq!(s.separate_count, 2);
        assert_eq!(s.system_count, 2);
        assert_eq!(s.cloud_count, 1);
        assert_eq!(s.primary_separate_drive.as_deref(), Some(r"D:\"));
    }

    #[test]
    fn summary_all_system_drive() {
        let folders = vec![
            mk_folder("desktop", r"C:\Users\gonza\Desktop", r"C:\"),
            mk_folder("downloads", r"C:\Users\gonza\Downloads", r"C:\"),
        ];
        let s = summarize_user_folders(&folders, r"C:\");
        assert_eq!(s.layout, "all_system");
        assert_eq!(s.separate_count, 0);
        assert_eq!(s.system_count, 2);
        assert!(s.primary_separate_drive.is_none());
    }

    #[test]
    fn real_host_folder_inspection_runs() {
        let folders = inspect_user_folders();
        assert_eq!(folders.len(), 6);
        let summary = summarize_user_folders(&folders, &util::system_drive_root());
        println!("REAL HOST FOLDER SUMMARY: {summary:?}");
        for f in &folders {
            println!("  - {} => {} (drive={}, on_sys={}, cloud={})", f.label, f.current.display(), f.drive, f.on_system_drive, f.cloud);
        }
        assert!(!summary.system_drive.is_empty());
    }
}
