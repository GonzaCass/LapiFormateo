use std::fs::{self, File};
use std::io::{Read, Write};
use std::process::Command;

use serde::Serialize;

use crate::downloads;

const REPO: &str = "GonzaCass/LapiFormateo";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, Serialize)]
pub struct UpdateInfo {
    pub current: String,
    pub latest: String,
    pub available: bool,
    pub url: Option<String>,
}

pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let mut old = exe.as_os_str().to_os_string();
        old.push(".old");
        let _ = fs::remove_file(old);
    }
}

fn parse_ver(s: &str) -> (u32, u32, u32) {
    let clean = s.trim().trim_start_matches(['v', 'V']);
    let mut parts = clean.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn check_update() -> Result<UpdateInfo, String> {
    let client = downloads::http_client()?;
    let json: serde_json::Value = client
        .get(format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .send()
        .map_err(|e| e.to_string())?
        .json()
        .map_err(|e| e.to_string())?;

    let latest = json["tag_name"].as_str().unwrap_or("").to_string();
    let url = json["assets"]
        .as_array()
        .and_then(|arr| {
            arr.iter().find(|a| {
                a["name"]
                    .as_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case("LapiFormateo.exe"))
            })
        })
        .and_then(|a| a["browser_download_url"].as_str())
        .map(|s| s.to_string());

    let available = !latest.is_empty()
        && url.is_some()
        && parse_ver(&latest) > parse_ver(CURRENT_VERSION);

    Ok(UpdateInfo {
        current: format!("v{CURRENT_VERSION}"),
        latest,
        available,
        url,
    })
}

pub fn apply_update(url: &str, log: &dyn Fn(String)) -> Result<(), String> {
    let expected_prefix = format!("https://github.com/{REPO}/releases/download/");
    if !url.starts_with(&expected_prefix) {
        return Err("URL de actualización no autorizada.".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut new_path = exe.as_os_str().to_os_string();
    new_path.push(".new");
    let new_path = std::path::PathBuf::from(new_path);

    let mut old_path = exe.as_os_str().to_os_string();
    old_path.push(".old");
    let old_path = std::path::PathBuf::from(old_path);

    log(format!("Descargando actualización desde {url}…"));
    let client = downloads::http_client()?;
    let mut resp = client.get(url).send().map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("GitHub devolvió HTTP {}", resp.status()));
    }
    let mut out = File::create(&new_path).map_err(|e| e.to_string())?;
    resp.copy_to(&mut out).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    drop(out);

    // Verify MZ PE header
    let mut hdr = [0u8; 2];
    File::open(&new_path)
        .and_then(|mut f| f.read_exact(&mut hdr))
        .map_err(|e| e.to_string())?;
    if &hdr != b"MZ" {
        let _ = fs::remove_file(&new_path);
        return Err("El archivo descargado no es un ejecutable válido de Windows.".into());
    }

    let _ = fs::remove_file(&old_path);
    fs::rename(&exe, &old_path).map_err(|e| format!("No se pudo preparar reemplazo: {e}"))?;
    if let Err(e) = fs::rename(&new_path, &exe) {
        let _ = fs::rename(&old_path, &exe);
        return Err(format!("No se pudo instalar la actualización: {e}"));
    }

    log("Actualización instalada. Reiniciando LapiFormateo…".into());
    Command::new(&exe).spawn().map_err(|e| e.to_string())?;
    std::process::exit(0);
}
