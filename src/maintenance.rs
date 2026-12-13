use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use winreg::enums::*;
use winreg::RegKey;

use crate::downloads;
use crate::util;

#[derive(Clone, Debug)]
pub struct RuntimePackage {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub description: &'static str,
    pub gaming_pack: bool,
}

#[derive(Clone, Debug)]
pub struct InstalledApp {
    pub id: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub install_date: String,
    pub uninstall_cmd: String,
}

pub fn runtimes() -> Vec<RuntimePackage> {
    vec![
        RuntimePackage { id: "Microsoft.DirectX", name: "DirectX End-User Runtime (DX9/10/11)", group: "DirectX y juegos", description: "Librerías d3dx9/xinput/xaudio para juegos clásicos y modernos.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.XNARedist", name: "Microsoft XNA Framework 4.0", group: "DirectX y juegos", description: "Requerido por títulos indie y clásicos de Windows.", gaming_pack: true },
        RuntimePackage { id: "CreativeTechnology.OpenAL", name: "OpenAL 1.1 Audio Runtime", group: "DirectX y juegos", description: "Motor de audio 3D para juegos clásicos y emuladores.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2015+.x64", name: "Visual C++ 2015–2022 (x64)", group: "Visual C++ (64 bits)", description: "Redistributable actual de 64 bits.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2015+.x86", name: "Visual C++ 2015–2022 (x86)", group: "Visual C++ (32 bits)", description: "Redistributable actual de 32 bits.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2013.x64", name: "Visual C++ 2013 (x64)", group: "Visual C++ (64 bits)", description: "Requerido por juegos de 2013–2018.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2013.x86", name: "Visual C++ 2013 (x86)", group: "Visual C++ (32 bits)", description: "Versión 32 bits de Visual C++ 2013.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2012.x64", name: "Visual C++ 2012 (x64)", group: "Visual C++ (64 bits)", description: "Requerido por juegos de 2012–2016.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2012.x86", name: "Visual C++ 2012 (x86)", group: "Visual C++ (32 bits)", description: "Versión 32 bits de Visual C++ 2012.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2010.x64", name: "Visual C++ 2010 SP1 (x64)", group: "Visual C++ (64 bits)", description: "Requerido por títulos de 2010–2014.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2010.x86", name: "Visual C++ 2010 SP1 (x86)", group: "Visual C++ (32 bits)", description: "Versión 32 bits de Visual C++ 2010.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2008.x64", name: "Visual C++ 2008 SP1 (x64)", group: "Visual C++ (64 bits)", description: "Requerido por juegos de 2008–2011.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2008.x86", name: "Visual C++ 2008 SP1 (x86)", group: "Visual C++ (32 bits)", description: "Versión 32 bits de Visual C++ 2008.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2005.x64", name: "Visual C++ 2005 SP1 (x64)", group: "Visual C++ (64 bits)", description: "Requerido por juegos de 2005–2008.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.VCRedist.2005.x86", name: "Visual C++ 2005 SP1 (x86)", group: "Visual C++ (32 bits)", description: "Versión 32 bits de Visual C++ 2005.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.DotNet.DesktopRuntime.9", name: ".NET 9 Desktop Runtime", group: ".NET Runtime", description: "Runtime para apps de escritorio .NET 9.", gaming_pack: false },
        RuntimePackage { id: "Microsoft.DotNet.DesktopRuntime.8", name: ".NET 8 Desktop Runtime (LTS)", group: ".NET Runtime", description: "Versión LTS para herramientas y mods.", gaming_pack: true },
        RuntimePackage { id: "Microsoft.DotNet.DesktopRuntime.6", name: ".NET 6 Desktop Runtime", group: ".NET Runtime", description: "Compatibilidad con utilidades .NET 6.", gaming_pack: false },
    ]
}

pub fn install_runtimes(selected: &[RuntimePackage], log: &dyn Fn(String), cancel: &AtomicBool) -> usize {
    let Some(wg) = downloads::winget_path() else {
        log("Falta WinGet (App Installer).".into());
        return selected.len();
    };
    let wg_s = wg.to_string_lossy().into_owned();
    let mut errors = 0;
    for pkg in selected {
        if cancel.load(Ordering::Relaxed) {
            break;
        }
        log(format!("Instalando {}…", pkg.name));
        match util::run_cmd(
            &wg_s,
            &["install", "--id", pkg.id, "--exact", "--source", "winget", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"],
            None,
        ) {
            Ok(out) if out.code == -1978335189i32 => log(format!("{} · ya está instalada.", pkg.name)),
            Ok(out) => match out.require() {
                Ok(s) => log(s),
                Err(e) => { errors += 1; log(format!("{} — {e}", pkg.name)); }
            },
            Err(e) => { errors += 1; log(format!("{} — {e}", pkg.name)); }
        }
    }
    errors
}

pub fn enable_netfx3(log: &dyn Fn(String)) -> Result<String, String> {
    if !util::is_admin() {
        return Err("Habilitar .NET Framework 3.5 requiere permisos de administrador.".into());
    }
    log("Habilitando .NET Framework 3.5 mediante DISM…".into());
    let dism = format!("{}\\System32\\dism.exe", std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into()));
    let res = util::run_cmd(&dism, &["/Online", "/Enable-Feature", "/FeatureName:NetFx3", "/All", "/NoRestart"], None)?;
    if res.code == 0 || res.code == 3010 {
        log(".NET Framework 3.5 habilitado.".into());
        Ok(".NET Framework 3.5 habilitado.".into())
    } else {
        Err(format!("DISM devolvió código {}. {}", res.code, res.details()))
    }
}

pub fn list_installed_apps() -> Vec<InstalledApp> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for (hive, flags, tag) in [
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY, "HKLM64"),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY, "HKLM32"),
        (HKEY_CURRENT_USER, KEY_READ, "HKCU"),
    ] {
        let root = RegKey::predef(hive);
        if let Ok(uninst) = root.open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Uninstall", flags) {
            for key_name in uninst.enum_keys().flatten() {
                if let Ok(sub) = uninst.open_subkey_with_flags(&key_name, flags) {
                    if sub.get_value::<u32, _>("SystemComponent").ok() == Some(1) {
                        continue;
                    }
                    if sub.get_value::<String, _>("ParentKeyName").is_ok() {
                        continue;
                    }
                    let Ok(name) = sub.get_value::<String, _>("DisplayName") else { continue };
                    let Ok(cmd) = sub.get_value::<String, _>("UninstallString") else { continue };
                    let name = name.trim().to_string();
                    let cmd = cmd.trim().to_string();
                    if name.is_empty() || cmd.is_empty() {
                        continue;
                    }
                    let version = sub.get_value::<String, _>("DisplayVersion").unwrap_or_default().trim().to_string();
                    let publisher = sub.get_value::<String, _>("Publisher").unwrap_or_default().trim().to_string();
                    let raw_date = sub.get_value::<String, _>("InstallDate").unwrap_or_default();
                    let install_date = if raw_date.len() == 8 {
                        format!("{}/{}/{}", &raw_date[6..8], &raw_date[4..6], &raw_date[0..4])
                    } else {
                        raw_date
                    };
                    if !seen.insert(format!("{name}|{version}").to_ascii_lowercase()) {
                        continue;
                    }
                    out.push(InstalledApp {
                        id: format!("{tag}:{key_name}"),
                        name,
                        publisher,
                        version,
                        install_date,
                        uninstall_cmd: cmd,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    out
}

pub fn uninstall_app(app: &InstalledApp, log: &dyn Fn(String)) -> Result<(), String> {
    log(format!("Lanzando desinstalador de {}…", app.name));
    let cmd = app.uninstall_cmd.trim();
    let mut child = if cmd.to_ascii_lowercase().contains("msiexec") {
        let fixed = cmd.replace("/I", "/X").replace("/i", "/X");
        Command::new("cmd").args(["/C", &fixed]).spawn()
    } else {
        Command::new("cmd").args(["/C", cmd]).spawn()
    }
    .map_err(|e| e.to_string())?;
    let status = child.wait().map_err(|e| e.to_string())?;
    log(format!("{} · desinstalador finalizado ({}).", app.name, status));
    Ok(())
}

pub fn clean_temp_files(log: &dyn Fn(String), cancel: &AtomicBool) -> (usize, u64) {
    let dirs = [
        std::env::temp_dir(),
        util::local_appdata().join("D3DSCache"),
        util::local_appdata().join(r"NVIDIA\DXCache"),
    ];
    let mut files = 0usize;
    let mut bytes = 0u64;
    for root in dirs {
        if !root.exists() {
            continue;
        }
        log(format!("Limpiando {}", root.display()));
        let mut stack: Vec<PathBuf> = vec![root];
        while let Some(dir) = stack.pop() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            if let Ok(rd) = fs::read_dir(&dir) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    if util::is_reparse_point(&p) {
                        continue;
                    }
                    if p.is_dir() {
                        stack.push(p);
                    } else if let Ok(m) = fs::metadata(&p) {
                        let len = m.len();
                        if fs::remove_file(&p).is_ok() {
                            files += 1;
                            bytes += len;
                        }
                    }
                }
            }
        }
    }
    log(format!(
        "Limpieza lista · {files} archivos eliminados ({:.1} MB liberados).",
        bytes as f64 / 1_048_576.0
    ));
    (files, bytes)
}
