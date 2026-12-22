use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use winreg::enums::*;
use winreg::RegKey;

use crate::discovery::HardwareInfo;
use crate::util;

pub const PLAN_FILE: &str = "lapiformateo-plan.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatPlan {
    #[serde(default = "default_ver")]
    pub version: u32,
    #[serde(default)]
    pub created_at: String,
    #[serde(default)]
    pub source_board: String,
    #[serde(default)]
    pub source_os: String,
    #[serde(default)]
    pub machine_guid: String,
    #[serde(default)]
    pub backup_manifest: Option<String>,
    #[serde(default)]
    pub drivers_dir: Option<String>,
    #[serde(default = "default_preset")]
    pub debloat_preset: String,
    #[serde(default)]
    pub selected_apps: Vec<String>,
    #[serde(default = "default_true")]
    pub install_gaming_runtimes: bool,
    #[serde(default)]
    pub folder_base: Option<String>,
    #[serde(default)]
    pub user_folders: HashMap<String, String>,
    #[serde(default)]
    pub completed_post_steps: Vec<String>,
    /// Ajustes elegidos uno por uno (perfil "custom").
    #[serde(default)]
    pub debloat_ids: Vec<String>,
    /// Ficha de discos de antes de formatear (ver sheet.rs).
    #[serde(default)]
    pub sheet: Option<serde_json::Value>,
}

fn default_ver() -> u32 { 1 }
fn default_preset() -> String { "recommended".into() }
fn default_true() -> bool { true }

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BiosGuide {
    pub brand: String,
    pub boot_key: String,
    pub bios_key: String,
    pub notes: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WizardStatus {
    pub current_guid: String,
    pub plan_path: Option<String>,
    pub plan: Option<FormatPlan>,
    pub formatted_detected: bool,
    pub bios_guide: BiosGuide,
}

pub fn current_machine_guid() -> String {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(r"SOFTWARE\Microsoft\Cryptography", KEY_READ | KEY_WOW64_64KEY)
        .ok()
        .and_then(|k| k.get_value::<String, _>("MachineGuid").ok())
        .unwrap_or_default()
}

pub fn bios_guide_for(manufacturer: &str, board: &str) -> BiosGuide {
    let text = format!("{manufacturer} {board}").to_ascii_lowercase();
    let (brand, boot, bios, notes) = if text.contains("asus") {
        ("ASUS", "F8", "Supr (Del) o F2", "Mantené o presioná repetidamente F8 apenas encienda el PC para abrir el Boot Menu y elegir «UEFI: tu USB».")
    } else if text.contains("msi") || text.contains("micro-star") {
        ("MSI", "F11", "Supr (Del)", "Presioná F11 al encender para el menú de arranque rápido y elegí la entrada UEFI de tu pendrive.")
    } else if text.contains("gigabyte") || text.contains("aorus") {
        ("Gigabyte / AORUS", "F12", "Supr (Del)", "Tocá F12 repetidamente en el logo de Gigabyte/AORUS y seleccioná tu USB en modo UEFI.")
    } else if text.contains("asrock") {
        ("ASRock", "F11", "F2 o Supr (Del)", "Presioná F11 al iniciar para elegir el pendrive UEFI sin cambiar el orden permanente de la BIOS.")
    } else if text.contains("lenovo") {
        ("Lenovo", "F12", "F2 (o Fn+F2)", "Usá F12 en el logo de Lenovo (en algunas notebooks también funciona el botón lateral Novo).")
    } else if text.contains("hp") || text.contains("hewlett") {
        ("HP", "F9", "F10 o Esc", "Presioná F9 al arrancar para el Boot Device Options, o Esc para el menú de inicio.")
    } else if text.contains("dell") || text.contains("alienware") {
        ("Dell / Alienware", "F12", "F2", "Presioná F12 en el logo de Dell para abrir el One-Time Boot Menu y elegir UEFI USB.")
    } else if text.contains("acer") {
        ("Acer", "F12", "F2", "Si F12 no responde, entrá con F2 a la BIOS y activá «F12 Boot Menu» en la pestaña Main.")
    } else {
        ("Genérico / UEFI", "F8, F11 o F12", "Supr (Del) o F2", "También podés mantener Shift + Reiniciar en Windows → Solucionar problemas → Opciones avanzadas → Configuración de firmware UEFI.")
    };
    BiosGuide {
        brand: brand.into(),
        boot_key: boot.into(),
        bios_key: bios.into(),
        notes: notes.into(),
    }
}

pub fn find_existing_plan() -> Option<(PathBuf, FormatPlan)> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join(PLAN_FILE));
        }
    }
    // Check roots and \LapiFormateo on mounted drives
    for letter in b'C'..=b'Z' {
        let root = PathBuf::from(format!("{}:\\", letter as char));
        if root.exists() {
            candidates.push(root.join(PLAN_FILE));
            candidates.push(root.join("LapiFormateo").join(PLAN_FILE));
        }
    }
    candidates.push(util::state_dir().join(PLAN_FILE));

    for path in candidates {
        if path.is_file() {
            if let Ok(raw) = fs::read_to_string(&path) {
                if let Ok(plan) = serde_json::from_str::<FormatPlan>(&raw) {
                    return Some((path, plan));
                }
            }
        }
    }
    None
}

pub fn status(hw: Option<&HardwareInfo>) -> WizardStatus {
    let current_guid = current_machine_guid();
    let bios_guide = match hw {
        Some(h) => bios_guide_for(&h.manufacturer, &h.board),
        None => bios_guide_for("", ""),
    };
    match find_existing_plan() {
        Some((path, plan)) => {
            let formatted_detected = !plan.machine_guid.is_empty()
                && !current_guid.is_empty()
                && !plan.machine_guid.eq_ignore_ascii_case(&current_guid);
            WizardStatus {
                current_guid,
                plan_path: Some(path.to_string_lossy().into_owned()),
                plan: Some(plan),
                formatted_detected,
                bios_guide,
            }
        }
        None => WizardStatus {
            current_guid,
            plan_path: None,
            plan: None,
            formatted_detected: false,
            bios_guide,
        },
    }
}

pub fn save_plan(
    dest_dir: &Path,
    mut plan: FormatPlan,
    copy_exe: bool,
    log: &dyn Fn(String),
) -> Result<PathBuf, String> {
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    if plan.created_at.is_empty() {
        plan.created_at = Utc::now().to_rfc3339();
    }
    if plan.machine_guid.is_empty() {
        plan.machine_guid = current_machine_guid();
    }

    let plan_path = dest_dir.join(PLAN_FILE);
    util::write_json_atomic(&plan_path, &plan)?;
    log(format!("Resumen del plan guardado en {}", plan_path.display()));

    // Keep a local mirror too
    let _ = util::write_json_atomic(&util::state_dir().join(PLAN_FILE), &plan);

    if copy_exe {
        if let Ok(exe) = std::env::current_exe() {
            let dst_exe = dest_dir.join("LapiFormateo.exe");
            if !exe.eq_ignore_ascii_case(&dst_exe) {
                fs::copy(&exe, &dst_exe).map_err(|e| format!("No se pudo copiar LapiFormateo.exe: {e}"))?;
                log(format!("LapiFormateo.exe copiado a {}", dst_exe.display()));
            }
        }
    }
    Ok(plan_path)
}

trait PathEqIgnoreCase {
    fn eq_ignore_ascii_case(&self, other: &Path) -> bool;
}

impl PathEqIgnoreCase for PathBuf {
    fn eq_ignore_ascii_case(&self, other: &Path) -> bool {
        self.to_string_lossy().eq_ignore_ascii_case(&other.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bios_guide_matches_major_brands() {
        assert_eq!(bios_guide_for("ASUSTeK COMPUTER INC.", "TUF GAMING X870-PLUS WIFI").boot_key, "F8");
        assert_eq!(bios_guide_for("Micro-Star International", "MAG B650").boot_key, "F11");
        assert_eq!(bios_guide_for("Gigabyte Technology", "AORUS ELITE").boot_key, "F12");
        assert_eq!(bios_guide_for("ASRock", "B650M Pro RS").boot_key, "F11");
        assert_eq!(bios_guide_for("HP", "Victus 16").boot_key, "F9");
        assert_eq!(bios_guide_for("Unknown Corp", "Custom Board").brand, "Genérico / UEFI");
    }

    #[test]
    fn save_plan_and_post_format_detection_simulation() {
        let dir = std::env::temp_dir().join(format!("lapi-plan-test-{}", uuid::Uuid::new_v4().simple()));
        let mut folders = HashMap::new();
        folders.insert("desktop".into(), r"D:\Gonza\Desktop".into());
        let plan = FormatPlan {
            version: 1,
            created_at: String::new(),
            source_board: "TUF GAMING X870-PLUS WIFI".into(),
            source_os: "Windows 11 Pro".into(),
            machine_guid: "OLD-MACHINE-GUID-0001".into(),
            backup_manifest: Some(r"D:\PostFormateo\Respaldos\respaldo.json".into()),
            drivers_dir: None,
            debloat_preset: "gaming".into(),
            selected_apps: vec!["Discord.Discord".into(), "Valve.Steam".into()],
            install_gaming_runtimes: true,
            folder_base: Some(r"D:\".into()),
            user_folders: folders,
            completed_post_steps: vec![],
            debloat_ids: vec![],
            sheet: None,
        };
        let saved = save_plan(&dir, plan, false, &|_| {}).unwrap();
        assert!(saved.exists());
        let raw = fs::read_to_string(&saved).unwrap();
        let parsed: FormatPlan = serde_json::from_str(&raw).unwrap();
        assert_eq!(parsed.debloat_preset, "gaming");
        assert_eq!(parsed.user_folders.get("desktop").map(String::as_str), Some(r"D:\Gonza\Desktop"));
        assert!(!parsed.created_at.is_empty());

        // Simulated GUID comparison: same GUID -> pre-format, different GUID -> post-format detected
        let same_guid = !parsed.machine_guid.eq_ignore_ascii_case("OLD-MACHINE-GUID-0001");
        let diff_guid = !parsed.machine_guid.eq_ignore_ascii_case("NEW-MACHINE-GUID-9999");
        assert!(!same_guid);
        assert!(diff_guid);

        let _ = fs::remove_dir_all(&dir);
    }
}
