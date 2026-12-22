use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::windows::fs::MetadataExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

pub fn env_dir(name: &str) -> PathBuf {
    std::env::var_os(name).map(PathBuf::from).unwrap_or_default()
}

pub fn user_home() -> PathBuf {
    env_dir("USERPROFILE")
}

pub fn roaming() -> PathBuf {
    env_dir("APPDATA")
}

pub fn local_appdata() -> PathBuf {
    env_dir("LOCALAPPDATA")
}

pub fn program_data() -> PathBuf {
    env_dir("ProgramData")
}

pub fn program_files() -> PathBuf {
    env_dir("ProgramFiles")
}

pub fn state_dir() -> PathBuf {
    local_appdata().join("PostFormateo")
}

pub fn logs_dir() -> PathBuf {
    state_dir().join("Actividad")
}

pub fn system_drive_root() -> String {
    let sys = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
    if sys.ends_with('\\') {
        sys
    } else {
        format!("{sys}\\")
    }
}

pub fn fmt_gb(bytes: u64) -> String {
    let gb = (bytes as f64 / 1_073_741_824.0).round() as u64;
    format!("{gb} GB")
}

pub fn fmt_mb(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else {
        format!("{mb:.0} MB")
    }
}

pub struct CmdOutput {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CmdOutput {
    pub fn details(&self) -> String {
        format!("{}\n{}", self.stdout.trim(), self.stderr.trim())
            .trim()
            .to_string()
    }

    pub fn require(self) -> Result<String, String> {
        if self.code == 0 {
            Ok(self.stdout.trim().to_string())
        } else {
            Err(format!("Código 0x{:08X}. {}", self.code as u32, self.details()))
        }
    }
}

pub fn run_cmd(
    program: &str,
    args: &[&str],
    vars: Option<&HashMap<String, String>>,
) -> Result<CmdOutput, String> {
    let mut cmd = Command::new(program);
    cmd.args(args).creation_flags(CREATE_NO_WINDOW);
    if let Some(map) = vars {
        for (k, v) in map {
            cmd.env(k, v);
        }
    }
    let out = cmd
        .output()
        .map_err(|e| format!("No se pudo iniciar {program}: {e}"))?;
    Ok(CmdOutput {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).trim().to_string(),
        stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
    })
}

pub fn run_powershell(
    script: &str,
    vars: Option<&HashMap<String, String>>,
) -> Result<CmdOutput, String> {
    let full = format!(
        "$ErrorActionPreference='Stop'; [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); $ProgressPreference='SilentlyContinue'; {script}"
    );
    let utf16: Vec<u8> = full.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    let encoded = base64_encode(&utf16);
    let ps = format!(
        "{}\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
        std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".into())
    );
    run_cmd(
        &ps,
        &[
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-EncodedCommand",
            &encoded,
        ],
        vars,
    )
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn open_shell(target: &str) -> Result<(), String> {
    if Path::new(target).is_absolute() && !target.starts_with("http") && !Path::new(target).exists()
    {
        return Err("Esa carpeta todavía no existe.".into());
    }
    Command::new("cmd")
        .args(["/C", "start", "", target])
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("No se pudo abrir {target}: {e}"))?;
    Ok(())
}

pub fn is_admin() -> bool {
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    use windows_sys::Win32::Foundation::CloseHandle;

    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut ret_len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elev as *mut _ as *mut _,
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        );
        CloseHandle(token);
        ok != 0 && elev.TokenIsElevated != 0
    }
}

pub fn elevate_self() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_str = exe.to_string_lossy().replace('\'', "''");
    let script = format!("Start-Process -FilePath '{exe_str}' -Verb RunAs");
    run_powershell(&script, None)?.require()?;
    Ok(())
}

pub fn is_reparse_point(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|m| (m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0)
        .unwrap_or(false)
}

/// Enlaces que Windows deja en Documentos (Mi música, Mis imágenes...) por compatibilidad. No guardan nada propio.
pub fn is_legacy_junction(path: &Path) -> bool {
    const HIDDEN_SYSTEM: u32 = 0x2 | 0x4;
    is_reparse_point(path) && fs::symlink_metadata(path).is_ok_and(|m| m.file_attributes() & HIDDEN_SYSTEM == HIDDEN_SYSTEM && m.file_attributes() & 0x10 != 0)
}

pub fn check_path_safe(path: &Path) -> Result<(), String> {
    let mut cur = path.to_path_buf();
    loop {
        if is_reparse_point(&cur) {
            return Err(format!(
                "La ruta incluye un enlace o archivo administrado por sincronización: {}",
                cur.display()
            ));
        }
        match cur.parent() {
            Some(p) if p != cur && !p.as_os_str().is_empty() => cur = p.to_path_buf(),
            _ => return Ok(()),
        }
    }
}

pub fn safe_child(root: &Path, relative: &str) -> Result<PathBuf, String> {
    if relative.is_empty() || Path::new(relative).is_absolute() {
        return Err(format!("Ruta inválida: {relative}"));
    }
    for part in relative.split(['\\', '/']) {
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with('.')
            || part.ends_with(' ')
        {
            return Err(format!("Ruta inválida en el respaldo: {relative}"));
        }
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        if matches!(
            stem.as_str(),
            "CON"
                | "PRN"
                | "AUX"
                | "NUL"
                | "COM1"
                | "COM2"
                | "COM3"
                | "COM4"
                | "COM5"
                | "COM6"
                | "COM7"
                | "COM8"
                | "COM9"
                | "LPT1"
                | "LPT2"
                | "LPT3"
                | "LPT4"
                | "LPT5"
                | "LPT6"
                | "LPT7"
                | "LPT8"
                | "LPT9"
        ) {
            return Err(format!("Nombre reservado de Windows: {relative}"));
        }
    }
    Ok(root.join(relative))
}

pub fn sha256_file(path: &Path, cancel: &AtomicBool) -> Result<String, String> {
    let mut file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Operación cancelada.".into());
        }
        let n = file.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode_upper(hasher.finalize()))
}

pub fn copy_verified(
    src: &Path,
    dst: &Path,
    expected_sha: Option<&str>,
    previous_bak: Option<&Path>,
    cancel: &AtomicBool,
) -> Result<String, String> {
    check_path_safe(src)?;
    check_path_safe(dst)?;
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = dst.with_file_name(format!(".lapiformateo-{}.tmp", Uuid::new_v4().simple()));
    let copy_res = (|| -> Result<String, String> {
        let mut input = File::open(src).map_err(|e| e.to_string())?;
        let mut output = File::create(&tmp).map_err(|e| e.to_string())?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Operación cancelada.".into());
            }
            let n = input.read(&mut buf).map_err(|e| e.to_string())?;
            if n == 0 {
                break;
            }
            output.write_all(&buf[..n]).map_err(|e| e.to_string())?;
            hasher.update(&buf[..n]);
        }
        output.sync_all().map_err(|e| e.to_string())?;
        drop(output);
        let checksum = hex::encode_upper(hasher.finalize());
        if let Some(exp) = expected_sha {
            if !exp.eq_ignore_ascii_case(&checksum) {
                return Err(format!("No coincide SHA-256: {}", src.display()));
            }
        }
        let verify = sha256_file(&tmp, cancel)?;
        if !verify.eq_ignore_ascii_case(&checksum) {
            return Err(format!("Error de verificación tras copiar: {}", src.display()));
        }
        if let Some(bak) = previous_bak {
            if dst.exists() {
                fs::rename(dst, bak).map_err(|e| e.to_string())?;
            }
        }
        fs::rename(&tmp, dst).map_err(|e| e.to_string())?;
        Ok(checksum)
    })();
    if copy_res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    copy_res
}

pub fn write_json_atomic<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension(format!("{}.tmp", Uuid::new_v4().simple()));
    let data = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let res = fs::write(&tmp, data)
        .and_then(|_| fs::rename(&tmp, path))
        .map_err(|e| e.to_string());
    if res.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    res
}

pub fn path_inside(root: &Path, candidate: &Path) -> bool {
    let r = root.to_string_lossy().to_ascii_lowercase();
    let c = candidate.to_string_lossy().to_ascii_lowercase();
    let r_trim = r.trim_end_matches('\\');
    let c_trim = c.trim_end_matches('\\');
    c_trim == r_trim || c_trim.starts_with(&format!("{r_trim}\\"))
}

pub fn running_processes() -> std::collections::HashSet<String> {
    let mut set = std::collections::HashSet::new();
    if let Ok(out) = run_cmd("tasklist", &["/FO", "CSV", "/NH"], None) {
        for line in out.stdout.lines() {
            if let Some(first) = line.split(',').next() {
                let name = first.trim_matches('"');
                let stem = name.strip_suffix(".exe").unwrap_or(name);
                if !stem.is_empty() {
                    set.insert(stem.to_ascii_lowercase());
                }
            }
        }
    }
    set
}

pub fn known_folder_path(guid: &windows_sys::core::GUID) -> io::Result<PathBuf> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;

    unsafe {
        let mut ptr = std::ptr::null_mut();
        let hr = SHGetKnownFolderPath(guid, 0x4000, std::ptr::null_mut(), &mut ptr);
        if hr != 0 || ptr.is_null() {
            return Err(io::Error::from_raw_os_error(hr));
        }
        let mut len = 0usize;
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        let s = String::from_utf16_lossy(slice);
        CoTaskMemFree(ptr as *const _);
        Ok(PathBuf::from(s))
    }
}

pub fn set_known_folder_path(guid: &windows_sys::core::GUID, path: &Path) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHSetKnownFolderPath};
    let wide: Vec<u16> = path
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let hr = SHSetKnownFolderPath(guid, 0, std::ptr::null_mut(), wide.as_ptr());
        if hr != 0 {
            return Err(format!("SHSetKnownFolderPath falló (HRESULT 0x{:08X})", hr as u32));
        }
        SHChangeNotify(0x0800_0000, 0, std::ptr::null(), std::ptr::null());
    }
    Ok(())
}
