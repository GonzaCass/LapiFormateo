#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod debloat;
mod discovery;
mod downloads;
mod drivers;
mod maintenance;
mod sheet;
mod updater;
mod usb;
mod util;
mod wizard;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use rust_embed::RustEmbed;
use serde_json::{json, Value};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::windows::WindowExtWindows;
use tao::window::{Icon, ResizeDirection, WindowBuilder};
use tao::platform::windows::WindowBuilderExtWindows;
use wry::http::Response;
use wry::WebViewBuilder;

const ICON_BYTES: &[u8] = include_bytes!("../PostFormateo.ico");
const GUIDE_PDF: &[u8] = include_bytes!("../docs/guia-instalar-windows.pdf");
const GUIDE_URL: &str = "https://drive.google.com/file/d/1LhkODg7DERrGxzh8jtxEof4eUBcoh8NV/view";

#[derive(RustEmbed)]
#[folder = "ui/"]
struct UiAssets;

pub fn ui_icon(name: &str) -> Option<Vec<u8>> {
    UiAssets::get(&format!("icons/{name}.png")).map(|f| f.data.into_owned())
}

#[derive(Debug)]
enum UserEvent {
    SendJs(String),
    SetTheme(bool),
    Window(String),
}

struct SharedState {
    hardware: Option<discovery::HardwareInfo>,
    custom_targets: Vec<backup::BackupTarget>,
    asus: Vec<drivers::AsusDriver>,
    updates: Vec<drivers::DriverUpdate>,
    installed_apps: Vec<maintenance::InstalledApp>,
    snapshot: Option<backup::LoadedSnapshot>,
    job_running: bool,
    cancel: Arc<AtomicBool>,
}

impl SharedState {
    fn new() -> Self {
        Self {
            hardware: None,
            custom_targets: vec![],
            asus: vec![],
            updates: vec![],
            installed_apps: vec![],
            snapshot: None,
            job_running: false,
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }
}

fn send_msg(proxy: &EventLoopProxy<UserEvent>, payload: Value) {
    if let Ok(json_str) = serde_json::to_string(&payload) {
        let js = format!("window.__lapiReceive && window.__lapiReceive({json_str});");
        let _ = proxy.send_event(UserEvent::SendJs(js));
    }
}

fn send_log(proxy: &EventLoopProxy<UserEvent>, msg: String) {
    let trimmed = msg.trim();
    if trimmed.is_empty() {
        return;
    }
    let now = chrono::Local::now().format("%H:%M:%S");
    let line = format!("[{now}] {trimmed}");
    send_msg(proxy, json!({ "kind": "log", "message": line }));
}

fn load_tao_icon() -> Option<Icon> {
    let img = image::load_from_memory(ICON_BYTES).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Icon::from_rgba(img.into_raw(), w, h).ok()
}

fn set_native_dark_titlebar(hwnd: isize, dark: bool) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    let val: i32 = if dark { 1 } else { 0 };
    unsafe {
        DwmSetWindowAttribute(
            hwnd as _,
            20,
            &val as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

fn set_round_corners(hwnd: isize) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    // DWMWA_WINDOW_CORNER_PREFERENCE = 33, DWMWCP_ROUND = 2 (Windows 11)
    let val: i32 = 2;
    unsafe {
        DwmSetWindowAttribute(hwnd as _, 33, &val as *const i32 as *const _, std::mem::size_of::<i32>() as u32);
    }
}

fn parse_unattend(data: &Value) -> usb::UnattendOptions {
    usb::UnattendOptions {
        bypass_requirements: data["bypassRequirements"].as_bool().unwrap_or(true),
        bypass_ms_account: data["bypassMicrosoftAccount"].as_bool().unwrap_or(true),
        skip_privacy: data["skipPrivacy"].as_bool().unwrap_or(true),
        disable_telemetry: data["disableTelemetry"].as_bool().unwrap_or(true),
        disable_ai_bloat: data["disableAiBloat"].as_bool().unwrap_or(true),
        remove_bloat_apps: data["removeBloatApps"].as_bool().unwrap_or(true),
        gaming_performance: data["gamingPerformance"].as_bool().unwrap_or(true),
        classic_explorer: data["classicExplorer"].as_bool().unwrap_or(true),
        copy_app_to_usb: data["copyAppToUsb"].as_bool().unwrap_or(true),
        local_user: data["localUser"].as_str().unwrap_or("").to_string(),
    }
}

fn ids_from(data: &Value) -> Vec<String> {
    data["ids"]
        .as_array()
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default()
}

fn snapshot_to_json(loaded: &backup::LoadedSnapshot) -> Value {
    json!({
        "root": loaded.root.to_string_lossy(),
        "created": loaded.snapshot.created,
        "files": loaded.snapshot.files.len(),
        "issues": loaded.snapshot.issues.len(),
        "targets": loaded.snapshot.targets.iter().map(|t| json!({
            "id": t.id,
            "group": t.group,
            "label": t.label,
            "directory": t.directory,
            "path": loaded.destinations.get(&t.id),
            "count": loaded.file_counts.get(&t.id).copied().unwrap_or(0)
        })).collect::<Vec<_>>()
    })
}

fn run_job<F>(
    proxy: &EventLoopProxy<UserEvent>,
    state: &Arc<Mutex<SharedState>>,
    title: &str,
    work: F,
) -> Result<Value, String>
where
    F: FnOnce(Arc<AtomicBool>) -> Result<Value, String>,
{
    let cancel = {
        let mut st = state.lock().unwrap();
        if st.job_running {
            return Err("Ya hay una tarea en curso.".into());
        }
        st.job_running = true;
        st.cancel.store(false, Ordering::Relaxed);
        st.cancel.clone()
    };
    send_msg(proxy, json!({ "kind": "job", "title": title }));
    send_log(proxy, title.to_string());
    let res = work(cancel.clone());
    {
        let mut st = state.lock().unwrap();
        st.job_running = false;
    }
    let canceled = cancel.load(Ordering::Relaxed);
    match &res {
        Ok(_) => send_msg(proxy, json!({ "kind": "jobDone", "title": title, "canceled": canceled, "error": false })),
        Err(e) => {
            send_log(proxy, e.clone());
            send_msg(proxy, json!({ "kind": "jobDone", "title": title, "canceled": canceled, "error": !canceled }));
        }
    }
    res
}

fn dispatch(
    action: &str,
    data: &Value,
    state: &Arc<Mutex<SharedState>>,
    proxy: &EventLoopProxy<UserEvent>,
) -> Result<Value, String> {
    match action {
        "local" => {
            let custom = state.lock().unwrap().custom_targets.clone();
            let b_list = backup::catalog(&custom);
            let folders = discovery::inspect_user_folders();
            let folder_summary = discovery::summarize_user_folders(&folders, &util::system_drive_root());
            let tweaks = debloat::user_tweaks();
            let deb = debloat::rules();
            let inbox = debloat::inbox_apps();
            let apps = downloads::catalog();
            let runtimes = maintenance::runtimes();
            let win_vers = usb::windows_versions();
            let distros = usb::linux_distros();

            Ok(json!({
                "backup": b_list.iter().map(|t| json!({
                    "id": t.id, "label": t.label, "group": t.group,
                    "path": t.path.to_string_lossy(), "custom": t.custom,
                    "present": t.present, "running": t.running,
                    "drive": t.drive, "onSystemDrive": t.on_system_drive
                })).collect::<Vec<_>>(),
                "folders": folders.iter().map(|f| json!({
                    "key": f.key, "label": f.label, "subfolder": f.subfolder,
                    "current": f.current.to_string_lossy(), "cloud": f.cloud,
                    "drive": f.drive, "onSystemDrive": f.on_system_drive
                })).collect::<Vec<_>>(),
                "folderSummary": folder_summary,
                "tweaks": tweaks.iter().map(|t| json!({
                    "id": t.id, "label": t.label, "description": t.description, "active": t.active
                })).collect::<Vec<_>>(),
                "debloat": deb.iter().map(|r| json!({
                    "id": r.id, "group": r.group, "label": r.label,
                    "description": r.description, "requiresAdmin": r.requires_admin,
                    "presets": r.presets, "active": r.active
                })).collect::<Vec<_>>(),
                "inbox": inbox.iter().map(|a| json!({ "id": a.package, "label": a.label })).collect::<Vec<_>>(),
                "apps": apps.iter().map(|a| json!({
                    "id": a.id, "name": a.name, "group": a.group,
                    "source": format!("{:?}", a.source), "portable": a.portable,
                    "description": a.description
                })).collect::<Vec<_>>(),
                "runtimes": runtimes.iter().map(|r| json!({
                    "id": r.id, "name": r.name, "group": r.group,
                    "description": r.description, "gamingPack": r.gaming_pack
                })).collect::<Vec<_>>(),
                "windowsVersions": win_vers.iter().map(|w| json!({
                    "id": w.id, "name": w.name, "era": if w.tag.contains("Retro") { "Retro" } else { "Actual" },
                    "tag": w.tag, "description": w.description, "url": w.url,
                    "supportsUnattend": !w.dual_arch && (w.id == "win11" || w.id == "win10"),
                    "architectures": if w.dual_arch { vec!["x64", "x86"] } else { vec!["x64"] }
                })).collect::<Vec<_>>(),
                "linuxDistros": distros.iter().map(|d| json!({
                    "id": d.id, "name": d.name, "category": d.category,
                    "description": d.description, "url": d.url
                })).collect::<Vec<_>>(),
                "winget": downloads::winget_path().is_some(),
                "admin": util::is_admin(),
                "driverTab": Value::Null
            }))
        }
        "hardware" => {
            let hw = discovery::detect_hardware()?;
            state.lock().unwrap().hardware = Some(hw.clone());
            Ok(json!({
                "board": hw.board, "build": hw.build, "manufacturer": hw.manufacturer,
                "os": hw.os, "cpu": hw.cpu, "gpus": hw.gpus, "memory": hw.memory,
                "asusSupported": hw.asus_supported,
                "volumes": hw.volumes.iter().map(|v| json!({
                    "root": v.root, "label": v.label, "free": v.free, "size": v.size, "separate": v.separate
                })).collect::<Vec<_>>(),
                "suggestedBackup": hw.suggested_backup,
                "recent": Value::Null
            }))
        }
        "versions" => {
            let map = downloads::detect_installed_versions();
            let obj: serde_json::Map<String, Value> = map
                .into_iter()
                .map(|(k, v)| (k, json!({ "installed": v.installed, "latest": v.latest })))
                .collect();
            Ok(Value::Object(obj))
        }
        "inbox" => {
            let set = debloat::installed_inbox_apps()?;
            Ok(json!(set.into_iter().collect::<Vec<_>>()))
        }
        "asus" => {
            let hw_opt = state.lock().unwrap().hardware.clone();
            let hw = match hw_opt {
                Some(h) => h,
                None => discovery::detect_hardware()?,
            };
            let list = drivers::fetch_asus_drivers(&hw)?;
            state.lock().unwrap().asus = list.clone();
            Ok(json!(list.iter().map(|d| json!({
                "id": d.id, "category": d.category, "name": d.name,
                "date": d.date, "match": d.match_text, "version": d.version
            })).collect::<Vec<_>>()))
        }
        "updates" => {
            let list = drivers::scan_windows_update()?;
            state.lock().unwrap().updates = list.clone();
            Ok(json!(list.iter().map(|u| json!({
                "id": u.id, "revision": u.revision, "name": u.name,
                "class": u.class, "provider": u.provider, "hardwareId": u.hardware_id, "downloaded": u.downloaded
            })).collect::<Vec<_>>()))
        }
        "usbDrives" => {
            let list = usb::list_usb_drives()?;
            Ok(json!(list.iter().map(|d| json!({
                "number": d.number, "friendlyName": d.friendly_name, "size": d.size, "letters": d.letters
            })).collect::<Vec<_>>()))
        }
        "installedApps" => {
            let list = maintenance::list_installed_apps();
            state.lock().unwrap().installed_apps = list.clone();
            Ok(json!(list.iter().map(|a| json!({
                "id": a.id, "name": a.name, "publisher": a.publisher,
                "version": a.version, "installDate": a.install_date
            })).collect::<Vec<_>>()))
        }
        "checkUpdate" => {
            let info = updater::check_update()?;
            Ok(serde_json::to_value(info).unwrap())
        }
        "wizardStatus" => {
            let hw = state.lock().unwrap().hardware.clone();
            let st = wizard::status(hw.as_ref());
            Ok(serde_json::to_value(st).unwrap())
        }
        "sheet" => Ok(serde_json::to_value(sheet::read()?).unwrap()),
        "esu" => {
            // Sin el servicio de diagnóstico, Windows Update no ofrece anotarse a las actualizaciones extendidas.
            if util::is_admin() {
                util::run_powershell("Set-Service DiagTrack -StartupType Automatic; Start-Service DiagTrack", None)?.require()?;
            }
            util::open_shell("ms-settings:windowsupdate")?;
            Ok(json!({ "prepared": util::is_admin() }))
        }
        "savePlanToUsb" => {
            let dir = PathBuf::from(data["path"].as_str().ok_or("Falta carpeta destino (por ej. tu USB).")?);
            let copy_exe = data["copyExe"].as_bool().unwrap_or(true);
            let plan: wizard::FormatPlan = serde_json::from_value(data["plan"].clone())
                .map_err(|e| format!("Plan inválido: {e}"))?;
            let p = proxy.clone();
            run_job(proxy, state, "Guardando LapiFormateo y resumen al USB", move |_| {
                let log = |m: String| send_log(&p, m);
                let sheet = plan.sheet.as_ref().and_then(sheet::file_contents);
                let out = wizard::save_plan(&dir, plan, copy_exe, &log)?;
                // Para seguir la instalación sin celular: se leen o imprimen desde cualquier compu.
                std::fs::write(dir.join("Guia-formatear-Windows.pdf"), GUIDE_PDF).map_err(|e| format!("No se pudo guardar la guía: {e}"))?;
                if let Some(text) = sheet {
                    std::fs::write(dir.join(sheet::SHEET_FILE), text).map_err(|e| format!("No se pudo guardar {}: {e}", sheet::SHEET_FILE))?;
                }
                Ok(json!({ "path": out.to_string_lossy(), "issues": 0 }))
            })
        }
        "applySelfUpdate" => {
            let url = data["url"].as_str().ok_or("Falta URL de actualización.")?.to_string();
            let p = proxy.clone();
            run_job(proxy, state, "Descargando actualización de LapiFormateo", move |_| {
                let log = |m: String| send_log(&p, m);
                updater::apply_update(&url, &log)?;
                Ok(json!({ "ok": true }))
            })
        }
        "cancel" => {
            state.lock().unwrap().cancel.store(true, Ordering::Relaxed);
            Ok(Value::Null)
        }
        "theme" => {
            let dark = data["dark"].as_bool().unwrap_or(true);
            let _ = proxy.send_event(UserEvent::SetTheme(dark));
            Ok(Value::Null)
        }
        "copy" => {
            if let Some(txt) = data["text"].as_str() {
                let mut env = HashMap::new();
                env.insert("LAPI_CLIP".into(), txt.to_string());
                let _ = util::run_powershell("Set-Clipboard -Value $env:LAPI_CLIP", Some(&env));
            }
            Ok(Value::Null)
        }
        "chooseFolder" => {
            let mut dlg = rfd::FileDialog::new();
            if let Some(init) = data["initial"].as_str() {
                if PathBuf::from(init).is_dir() {
                    dlg = dlg.set_directory(init);
                }
            }
            Ok(match dlg.pick_folder() {
                Some(p) => json!(p.to_string_lossy()),
                None => Value::Null,
            })
        }
        "add" => {
            let is_dir = data["directory"].as_bool().unwrap_or(false);
            let picked = if is_dir {
                rfd::FileDialog::new().pick_folder()
            } else {
                rfd::FileDialog::new().pick_file()
            };
            let Some(p) = picked else { return Ok(Value::Null); };
            let label = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string_lossy().into_owned());
            let id = format!("custom-{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
            let drive = discovery::drive_root_of(&p);
            let sys_root = discovery::drive_root_of(std::path::Path::new(&util::system_drive_root()));
            let on_system_drive = drive.is_empty() || drive.eq_ignore_ascii_case(&sys_root);
            let target = backup::BackupTarget {
                id: id.clone(), group: "Personalizado".into(), label: label.clone(),
                path: p.clone(), filter: backup::FilterKind::All, custom: true, present: true, running: vec![],
                drive: drive.clone(), on_system_drive
            };
            state.lock().unwrap().custom_targets.push(target);
            Ok(json!({ "id": id, "label": label, "group": "Personalizado", "path": p.to_string_lossy(), "custom": true, "present": true, "running": [], "drive": drive, "onSystemDrive": on_system_drive }))
        }
        "diskCheck" => {
            let path = data["path"].as_str().unwrap_or("");
            let sys = util::system_drive_root().to_ascii_lowercase();
            Ok(json!(path.to_ascii_lowercase().starts_with(&sys)))
        }
        "backup" => {
            let dst = PathBuf::from(data["path"].as_str().ok_or("Falta carpeta destino.")?);
            let skip = data["skip"].as_str().map(PathBuf::from);
            let ids: HashSet<String> = ids_from(data).into_iter().collect();
            let custom = state.lock().unwrap().custom_targets.clone();
            let targets: Vec<backup::BackupTarget> = backup::catalog(&custom).into_iter().filter(|t| ids.contains(&t.id)).collect();
            let p = proxy.clone();
            run_job(proxy, state, "Creando respaldo (SHA-256)", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let (root, issues) = backup::create_backup(&dst, &targets, skip.as_deref(), &log, &cancel)?;
                Ok(json!({ "root": root.to_string_lossy(), "manifest": root.join(backup::MANIFEST).to_string_lossy(), "issues": issues }))
            })
        }
        "openSnapshot" => {
            let Some(p) = rfd::FileDialog::new().add_filter("Respaldo", &["json"]).pick_file() else { return Ok(Value::Null); };
            let loaded = backup::load_snapshot(&p)?;
            let out = snapshot_to_json(&loaded);
            state.lock().unwrap().snapshot = Some(loaded);
            Ok(out)
        }
        "loadSnapshot" => {
            let path = PathBuf::from(data["path"].as_str().ok_or("Falta ruta.")?);
            let loaded = backup::load_snapshot(&path)?;
            let out = snapshot_to_json(&loaded);
            state.lock().unwrap().snapshot = Some(loaded);
            Ok(out)
        }
        "restorePath" => {
            let id = data["id"].as_str().ok_or("Falta id.")?;
            let is_dir = state.lock().unwrap().snapshot.as_ref().and_then(|s| s.snapshot.targets.iter().find(|t| t.id == id)).map(|t| t.directory).unwrap_or(true);
            let picked = if is_dir { rfd::FileDialog::new().pick_folder() } else { rfd::FileDialog::new().save_file() };
            Ok(match picked {
                Some(p) => {
                    if let Some(ref mut snap) = state.lock().unwrap().snapshot {
                        snap.destinations.insert(id.into(), p.to_string_lossy().into_owned());
                    }
                    json!(p.to_string_lossy())
                }
                None => Value::Null,
            })
        }
        "verify" => {
            let snap = state.lock().unwrap().snapshot.clone().ok_or("Abrí un respaldo primero.")?;
            let p = proxy.clone();
            run_job(proxy, state, "Verificando respaldo (SHA-256)", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let issues = backup::verify_snapshot(&snap, None, &log, &cancel)?;
                Ok(json!({ "issues": issues }))
            })
        }
        "restore" => {
            let mut snap = state.lock().unwrap().snapshot.clone().ok_or("Abrí un respaldo primero.")?;
            if let Some(obj) = data["paths"].as_object() {
                for (k, v) in obj {
                    if let Some(s) = v.as_str() {
                        snap.destinations.insert(k.clone(), s.to_string());
                    }
                }
            }
            let sel: HashSet<String> = ids_from(data).into_iter().collect();
            let replace = data["replace"].as_bool().unwrap_or(false);
            let p = proxy.clone();
            run_job(proxy, state, "Restaurando respaldo", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let issues = backup::restore_snapshot(&snap, &sel, replace, &log, &cancel)?;
                Ok(json!({ "issues": issues }))
            })
        }
        "move" => {
            let keys = ids_from(data);
            let base = PathBuf::from(data["path"].as_str().ok_or("Falta carpeta base.")?);
            let p = proxy.clone();
            run_job(proxy, state, "Cambiando ubicaciones de carpetas", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let issues = discovery::move_user_folders(&keys, &base, &log, &cancel);
                Ok(json!({ "issues": issues }))
            })
        }
        "undoFolders" => Ok(json!({ "issues": 0 })),
        "packages" => {
            let ids: HashSet<String> = ids_from(data).into_iter().collect();
            let install = data["install"].as_bool().unwrap_or(false);
            let folder = data["path"].as_str().map(PathBuf::from);
            let sel: Vec<downloads::AppPackage> = downloads::catalog().into_iter().filter(|a| ids.contains(a.id)).collect();
            let p = proxy.clone();
            run_job(proxy, state, if install { "Instalando programas" } else { "Descargando instaladores" }, move |cancel| {
                let log = |m: String| send_log(&p, m);
                let issues = downloads::process_packages(&sel, folder.as_deref(), install, &log, &cancel);
                Ok(json!({ "issues": issues }))
            })
        }
        "downloadAsus" => {
            let ids: HashSet<String> = ids_from(data).into_iter().collect();
            let dir = PathBuf::from(data["path"].as_str().ok_or("Falta carpeta.")?);
            let sel: Vec<drivers::AsusDriver> = state.lock().unwrap().asus.iter().filter(|d| ids.contains(&d.id)).cloned().collect();
            let p = proxy.clone();
            run_job(proxy, state, "Descargando controladores ASUS", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let issues = drivers::download_asus(&sel, &dir, &log, &cancel);
                Ok(json!({ "issues": issues }))
            })
        }
        "applyUpdates" => {
            let ids: HashSet<String> = ids_from(data).into_iter().collect();
            let install = data["install"].as_bool().unwrap_or(false);
            let sel: Vec<drivers::DriverUpdate> = state.lock().unwrap().updates.iter().filter(|u| ids.contains(&u.id)).cloned().collect();
            let p = proxy.clone();
            run_job(proxy, state, if install { "Instalando drivers" } else { "Descargando drivers" }, move |_| {
                let log = |m: String| send_log(&p, m);
                let issues = drivers::apply_windows_updates(&sel, install, &log)?;
                Ok(json!({ "issues": issues }))
            })
        }
        "exportDrivers" => {
            let dir = PathBuf::from(data["path"].as_str().ok_or("Falta carpeta.")?);
            let p = proxy.clone();
            run_job(proxy, state, "Exportando controladores (PnPUtil)", move |_| {
                let log = |m: String| send_log(&p, m);
                let path = drivers::export_drivers(&dir, &log)?;
                Ok(json!({ "path": path, "issues": 0 }))
            })
        }
        "importDrivers" => {
            let dir = PathBuf::from(data["path"].as_str().ok_or("Falta carpeta.")?);
            let p = proxy.clone();
            run_job(proxy, state, "Instalando drivers INF (PnPUtil)", move |_| {
                let log = |m: String| send_log(&p, m);
                drivers::import_drivers(&dir, &log)?;
                Ok(json!({ "issues": 0 }))
            })
        }
        "removeApps" => {
            let ids = ids_from(data);
            let p = proxy.clone();
            run_job(proxy, state, "Desinstalando aplicaciones opcionales", move |_| {
                let log = |m: String| send_log(&p, m);
                let issues = debloat::remove_inbox_apps(&ids, &log);
                Ok(json!({ "issues": issues }))
            })
        }
        "tweaks" => {
            let ids = ids_from(data);
            let undo = data["undo"].as_bool().unwrap_or(false);
            let p = proxy.clone();
            run_job(proxy, state, if undo { "Revirtiendo ajustes" } else { "Aplicando ajustes" }, move |_| {
                let log = |m: String| send_log(&p, m);
                let issues = debloat::apply_user_tweaks(&ids, undo, &log);
                Ok(json!({ "issues": issues }))
            })
        }
        "debloat" => {
            let ids = ids_from(data);
            let undo = data["undo"].as_bool().unwrap_or(false);
            let p = proxy.clone();
            run_job(proxy, state, if undo { "Revirtiendo debloat" } else { "Aplicando debloat y optimización" }, move |_| {
                let log = |m: String| send_log(&p, m);
                let issues = debloat::run_debloat(&ids, undo, &log);
                Ok(json!({ "issues": issues }))
            })
        }
        "restorePoint" => {
            let p = proxy.clone();
            run_job(proxy, state, "Creando punto de restauración", move |_| {
                let log = |m: String| send_log(&p, m);
                let msg = debloat::create_restore_point(&log)?;
                Ok(json!({ "message": msg, "issues": 0 }))
            })
        }
        "chooseIso" => {
            let Some(p) = rfd::FileDialog::new().add_filter("Imagen ISO", &["iso"]).pick_file() else { return Ok(Value::Null); };
            let info = usb::inspect_iso(&p)?;
            Ok(json!({
                "path": info.path, "name": info.name, "size": info.size,
                "imageFile": info.image_file, "imageSize": info.image_size,
                "needsSplit": info.needs_split, "editions": info.editions
            }))
        }
        "saveSession" => {
            // Guarda las elecciones del usuario antes de relanzar como administrador.
            let path = util::state_dir().join("session.json");
            std::fs::create_dir_all(util::state_dir()).map_err(|e| e.to_string())?;
            std::fs::write(&path, serde_json::to_vec(&data["data"]).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            Ok(Value::Null)
        }
        "loadSession" => {
            let path = util::state_dir().join("session.json");
            let Ok(bytes) = std::fs::read(&path) else { return Ok(Value::Null) };
            let _ = std::fs::remove_file(&path);
            Ok(serde_json::from_slice(&bytes).unwrap_or(Value::Null))
        }
        "firmware" => {
            use windows_sys::Win32::System::SystemInformation::{GetFirmwareType, FIRMWARE_TYPE};
            let mut t: FIRMWARE_TYPE = 0;
            let ok = unsafe { GetFirmwareType(&mut t) } != 0;
            Ok(json!({ "uefi": ok && t == 2 }))
        }
        "rebootFirmware" => {
            let admin = util::is_admin();
            let script = if admin {
                "& \"$env:SystemRoot\\System32\\shutdown.exe\" /r /fw /t 5".to_string()
            } else {
                "Start-Process -FilePath \"$env:SystemRoot\\System32\\shutdown.exe\" -ArgumentList '/r','/fw','/t','5' -Verb RunAs -WindowStyle Hidden".to_string()
            };
            util::run_powershell(&script, None)?.require()?;
            Ok(json!({ "ok": true }))
        }
        "guide" => {
            let code = qrcode::QrCode::new(GUIDE_URL.as_bytes()).map_err(|e| e.to_string())?;
            let svg = code.render::<qrcode::render::svg::Color>().min_dimensions(180, 180).quiet_zone(true)
                .dark_color(qrcode::render::svg::Color("#000000")).light_color(qrcode::render::svg::Color("#ffffff")).build();
            Ok(json!({ "svg": svg, "url": GUIDE_URL }))
        }
        "openGuide" => {
            let path = util::state_dir().join("guia-instalar-windows.pdf");
            std::fs::create_dir_all(util::state_dir()).map_err(|e| e.to_string())?;
            std::fs::write(&path, GUIDE_PDF).map_err(|e| e.to_string())?;
            util::open_shell(&path.to_string_lossy())?;
            Ok(Value::Null)
        }
        "findIso" => {
            // Busca en Descargas la ISO de Windows más reciente (bajada por el usuario desde la página oficial).
            let dir = PathBuf::from(std::env::var("USERPROFILE").unwrap_or_default()).join("Downloads");
            let other = if data["os"].as_str() == Some("win10") { "win11" } else { "win10" };
            let mut best: Option<(std::time::SystemTime, PathBuf, u64)> = None;
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let p = e.path();
                    let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
                    if !name.ends_with(".iso") || !name.contains("win") || name.contains(other) { continue; }
                    let Ok(md) = e.metadata() else { continue };
                    if md.len() < 3_000_000_000 { continue; }
                    let Ok(m) = md.modified() else { continue };
                    if best.as_ref().map_or(true, |b| m > b.0) { best = Some((m, p, md.len())); }
                }
            }
            Ok(match best {
                Some((_, p, size)) => json!({ "path": p.to_string_lossy(), "name": p.file_name().map(|n| n.to_string_lossy().into_owned()), "size": size }),
                None => Value::Null,
            })
        }
        "inspectIso" => {
            let p = PathBuf::from(data["path"].as_str().ok_or("Falta ISO.")?);
            let info = usb::inspect_iso(&p)?;
            Ok(json!({
                "path": info.path, "name": info.name, "size": info.size,
                "imageFile": info.image_file, "imageSize": info.image_size,
                "needsSplit": info.needs_split, "editions": info.editions
            }))
        }
        "exportUnattend" => {
            let dir = PathBuf::from(data["path"].as_str().ok_or("Falta carpeta.")?);
            let opts = parse_unattend(data);
            let p = proxy.clone();
            run_job(proxy, state, "Generando autounattend.xml y scripts", move |_| {
                let log = |m: String| send_log(&p, m);
                let out = usb::export_unattend(&dir, &opts, &log)?;
                Ok(json!({ "path": out.to_string_lossy(), "issues": 0 }))
            })
        }
        "createUsb" => {
            let disk = data["diskNumber"].as_i64().ok_or("Falta disco USB.")? as i32;
            let iso_path = PathBuf::from(data["isoPath"].as_str().ok_or("Falta ISO.")?);
            let opts = parse_unattend(data);
            let p = proxy.clone();
            run_job(proxy, state, "Preparando USB booteable con Windows", move |_| {
                let log = |m: String| send_log(&p, m);
                let info = usb::inspect_iso(&iso_path)?;
                let root = usb::create_windows_usb(disk, &info, &opts, &log)?;
                Ok(json!({ "path": root, "issues": 0 }))
            })
        }
        "chooseLinuxImage" => {
            let Some(p) = rfd::FileDialog::new().add_filter("Imágenes booteables", &["iso", "img", "gz"]).pick_file() else { return Ok(Value::Null); };
            let info = usb::inspect_linux_image(&p)?;
            Ok(json!({ "path": info.path.to_string_lossy(), "name": info.name, "size": info.size, "format": info.format, "compressed": info.compressed }))
        }
        "flashLinuxUsb" => {
            let disk = data["diskNumber"].as_i64().ok_or("Falta disco USB.")? as i32;
            let img_path = PathBuf::from(data["imagePath"].as_str().ok_or("Falta imagen.")?);
            let p = proxy.clone();
            run_job(proxy, state, "Grabando imagen Linux/Retro en USB", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let info = usb::inspect_linux_image(&img_path)?;
                let drive = usb::flash_raw_usb(disk, &info, &log, &cancel)?;
                Ok(json!({ "drive": drive, "issues": 0 }))
            })
        }
        "installRuntimes" => {
            let ids: HashSet<String> = ids_from(data).into_iter().collect();
            let sel: Vec<maintenance::RuntimePackage> = maintenance::runtimes().into_iter().filter(|r| ids.contains(r.id)).collect();
            let p = proxy.clone();
            run_job(proxy, state, "Instalando librerías y redistributables", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let issues = maintenance::install_runtimes(&sel, &log, &cancel);
                Ok(json!({ "issues": issues }))
            })
        }
        "enableNetFx3" => {
            let p = proxy.clone();
            run_job(proxy, state, "Habilitando .NET Framework 3.5", move |_| {
                let log = |m: String| send_log(&p, m);
                let msg = maintenance::enable_netfx3(&log)?;
                Ok(json!({ "message": msg, "issues": 0 }))
            })
        }
        "uninstallApp" => {
            let id = data["id"].as_str().ok_or("Falta id.")?;
            let app = state.lock().unwrap().installed_apps.iter().find(|a| a.id == id).cloned()
                .ok_or("El programa ya no está en la lista. Actualizá el listado.")?;
            let p = proxy.clone();
            run_job(proxy, state, &format!("Desinstalando {}", app.name), move |_| {
                let log = |m: String| send_log(&p, m);
                maintenance::uninstall_app(&app, &log)?;
                Ok(json!({ "issues": 0 }))
            })
        }
        "cleanTemp" => {
            let p = proxy.clone();
            run_job(proxy, state, "Limpiando temporales y caché de shaders", move |cancel| {
                let log = |m: String| send_log(&p, m);
                let (files, bytes) = maintenance::clean_temp_files(&log, &cancel);
                Ok(json!({ "files": files, "mb": (bytes as f64 / 1_048_576.0 * 10.0).round() / 10.0, "issues": 0 }))
            })
        }
        "elevate" => {
            util::elevate_self()?;
            std::process::exit(0);
        }
        "openPath" => {
            let p = data["path"].as_str().ok_or("Falta ruta.")?;
            util::open_shell(p)?;
            Ok(Value::Null)
        }
        "open" => {
            let link = data["link"].as_str().ok_or("Falta destino.")?;
            let id = data["id"].as_str().unwrap_or("");
            let arch = data["arch"].as_str();
            let target = match link {
                "vendor" => downloads::catalog().into_iter().find(|a| a.id == id).map(|a| a.page.to_string()).ok_or("Programa no encontrado.")?,
                "store" => debloat::inbox_apps().into_iter().find(|a| a.package == id).map(|a| format!("ms-windows-store://pdp/?ProductId={}", a.store_id)).ok_or("App no encontrada.")?,
                "asus" => drivers::ASUS_PAGE.to_string(),
                "windowsUpdate" => "ms-settings:windowsupdate".into(),
                "startup" => "ms-settings:startupapps".into(),
                "storage" => "ms-settings:storagesense".into(),
                "capture" => "ms-settings:gaming-gamedvr".into(),
                "appInstaller" => "https://apps.microsoft.com/detail/9NBLGGH4NNS1".into(),
                "windows11" => "https://www.microsoft.com/software-download/windows11".into(),
                "winver" => {
                    let w = usb::windows_versions().into_iter().find(|w| w.id == id).ok_or("Versión no encontrada.")?;
                    usb::url_for_arch(w.url, arch)
                }
                "distro" => usb::linux_distros().into_iter().find(|d| d.id == id).map(|d| d.url.to_string()).ok_or("Distro no encontrada.")?,
                "portable" => util::state_dir().join("Portables").to_string_lossy().into_owned(),
                "installers" => util::state_dir().join("Instaladores").to_string_lossy().into_owned(),
                "logs" => util::logs_dir().to_string_lossy().into_owned(),
                _ => return Err("Destino desconocido.".into()),
            };
            util::open_shell(&target)?;
            Ok(Value::Null)
        }
        _ => Err(format!("Acción desconocida: {action}")),
    }
}

fn fatal(text: &str) -> ! {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(text).as_ptr(), wide("LapiFormateo").as_ptr(), MB_ICONERROR) };
    std::process::exit(1)
}

fn main() {
    updater::cleanup_old_binary();

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    // En pantallas bajas (1366x768, 1280x800) el pie quedaba debajo de la barra de tareas.
    let screen = event_loop.primary_monitor().map(|m| m.size().to_logical::<f64>(m.scale_factor())).unwrap_or(LogicalSize::new(1920.0, 1080.0));
    let (w, h) = (1280f64.min(screen.width - 40.0), 850f64.min(screen.height - 100.0));
    let mut wb = WindowBuilder::new()
        .with_title("LapiFormateo")
        .with_inner_size(LogicalSize::new(w, h))
        .with_position(tao::dpi::LogicalPosition::new((screen.width - w) / 2.0, (screen.height - 48.0 - h) / 2.0))
        .with_min_inner_size(LogicalSize::new(820.0, 590.0))
        .with_decorations(false)
        .with_undecorated_shadow(true);
    if let Some(ico) = load_tao_icon() {
        wb = wb.with_window_icon(Some(ico));
    }
    let window = wb.build(&event_loop).expect("No se pudo crear la ventana");
    let hwnd = window.hwnd();
    set_native_dark_titlebar(hwnd, true);
    set_round_corners(hwnd);

    let state = Arc::new(Mutex::new(SharedState::new()));
    let ipc_state = state.clone();
    let ipc_proxy = proxy.clone();

    // WebView2 guarda sus datos al lado del .exe. Desde un CD o un pendrive protegido no puede y el programa se cerraba solo.
    let beside_exe = std::env::current_exe().ok().map(|p| { let mut n = p.into_os_string(); n.push(".WebView2"); std::path::PathBuf::from(n) }).filter(|p| p.is_dir());
    let mut web_context = wry::WebContext::new(Some(beside_exe.unwrap_or_else(|| util::local_appdata().join("LapiFormateo").join("WebView2"))));

    let webview = WebViewBuilder::with_web_context(&mut web_context)
        .with_custom_protocol("lapi".into(), |_id, req| {
            let path = req.uri().path().trim_start_matches('/');
            let file_path = if path.is_empty() { "index.html" } else { path };
            match UiAssets::get(file_path) {
                Some(content) => {
                    let mime = if file_path.ends_with(".html") {
                        "text/html; charset=utf-8"
                    } else if file_path.ends_with(".css") {
                        "text/css; charset=utf-8"
                    } else if file_path.ends_with(".js") {
                        "text/javascript; charset=utf-8"
                    } else if file_path.ends_with(".png") {
                        "image/png"
                    } else {
                        "application/octet-stream"
                    };
                    Response::builder()
                        .status(200)
                        .header("Content-Type", mime)
                        .header("Cache-Control", "no-store")
                        .body(content.data.into_owned().into())
                        .unwrap()
                }
                None => Response::builder().status(404).body(Vec::new().into()).unwrap(),
            }
        })
        .with_ipc_handler(move |req| {
            let body = req.body().clone();
            if let Some(cmd) = body.strip_prefix("win:") {
                let _ = ipc_proxy.send_event(UserEvent::Window(cmd.to_string()));
                return;
            }
            let st = ipc_state.clone();
            let px = ipc_proxy.clone();
            thread::spawn(move || {
                let Ok(msg) = serde_json::from_str::<Value>(&body) else { return };
                let id = msg["id"].as_i64().unwrap_or(0);
                let action = msg["action"].as_str().unwrap_or("");
                let data = &msg["data"];
                match dispatch(action, data, &st, &px) {
                    Ok(result) => send_msg(&px, json!({ "kind": "reply", "id": id, "result": result })),
                    Err(err) => send_msg(&px, json!({ "kind": "reply", "id": id, "error": err })),
                }
            });
        })
        .with_url("http://lapi.localhost/index.html")
        .build(&window)
        .unwrap_or_else(|e| fatal(&format!("No se pudo abrir la interfaz. Puede faltar Microsoft Edge WebView2 en este Windows.\n\nDetalle: {e}")));

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::SendJs(js)) => {
                let _ = webview.evaluate_script(&js);
            }
            Event::UserEvent(UserEvent::SetTheme(dark)) => {
                set_native_dark_titlebar(hwnd, dark);
            }
            Event::UserEvent(UserEvent::Window(cmd)) => {
                let dir = |d| { let _ = window.drag_resize_window(d); };
                match cmd.as_str() {
                    "drag" => { let _ = window.drag_window(); }
                    "min" => window.set_minimized(true),
                    "max" => window.set_maximized(!window.is_maximized()),
                    "close" => *control_flow = ControlFlow::Exit,
                    "n" => dir(ResizeDirection::North),
                    "s" => dir(ResizeDirection::South),
                    "e" => dir(ResizeDirection::East),
                    "w" => dir(ResizeDirection::West),
                    "ne" => dir(ResizeDirection::NorthEast),
                    "nw" => dir(ResizeDirection::NorthWest),
                    "se" => dir(ResizeDirection::SouthEast),
                    "sw" => dir(ResizeDirection::SouthWest),
                    _ => {}
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let js = format!("window.__lapiWin && window.__lapiWin({});", window.is_maximized());
                let _ = webview.evaluate_script(&js);
            }
            _ => {}
        }
    });
}
