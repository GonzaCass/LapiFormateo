//! Ficha de la PC: qué particiones se borran, cuáles se quedan y si cumple los requisitos de Windows 11.
//! Solo lee. No guarda claves de BitLocker ni de producto.
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::util;

pub const SHEET_FILE: &str = "Mis-discos.txt";

const EFI: &str = "c12a7328-f81f-11d2-ba4b-00a0c93ec93b";
const MSR: &str = "e3c9e316-0b5c-4db8-817d-f92df00215ae";
const RECOVERY: &str = "de94bba4-06d1-4d40-a16a-bfd50179d6ac";
const LINUX: [&str; 4] = ["0fc63daf-8483-4772-8e79-3d69d8477de4", "4f68bce3-e8cd-4db1-96e7-fbcaf984b709", "0657fd6d-a4ab-43c4-84e5-0933c84b4f4f", "e6d6d379-f507-44c2-a23c-238f2a3df928"];

#[derive(Clone, Debug, Deserialize)]
struct RawDisk { number: i32, #[serde(default)] name: String, size: u64, #[serde(default)] usb: bool }
#[derive(Clone, Debug, Default, Deserialize)]
struct RawPart {
    disk: i32, number: u32, size: u64,
    #[serde(default)] letter: String,
    #[serde(default)] label: String,
    #[serde(default)] gpt: String,
    #[serde(default)] system: bool,
    /// System.Volume.BitLockerProtection: 1 cifrada, 3 cifrándose, 5 suspendida, 6 bloqueada. Los demás valores no piden clave.
    #[serde(default)] locked: i32,
}
#[derive(Clone, Debug, Deserialize)]
struct Raw {
    windows: String, disks: Vec<RawDisk>, parts: Vec<RawPart>,
    #[serde(default)] pc: String, #[serde(default)] os: String, #[serde(default)] cpu: String,
    #[serde(default)] memory: u64, #[serde(default)] uefi: bool, #[serde(default)] tpm2: bool,
    secure: Option<bool>, activated: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Part { pub disk: i32, pub number: u32, pub name: String, pub letter: String, pub label: String, pub size: u64, pub size_text: String, pub delete: bool, pub encrypted: bool }
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Disk { pub number: i32, pub name: String, pub size: u64, pub size_text: String, pub usb: bool, pub parts: Vec<Part> }
#[derive(Clone, Debug, Serialize)]
pub struct Check { pub name: String, pub ok: Option<bool>, pub detail: String }
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sheet {
    pub pc: String, pub os: String, pub activated: Option<bool>, pub disks: Vec<Disk>, pub checks: Vec<Check>,
    /// true: cumple; false: no cumple; null: no se pudo confirmar.
    pub win11: Option<bool>,
    pub warnings: Vec<String>, pub text: String, pub qr: Option<String>,
}

/// El instalador muestra MB hasta 1 GB y después GB con un decimal.
fn size_text(bytes: u64) -> String {
    let mb = bytes as f64 / 1_048_576.0;
    if mb < 1024.0 { format!("{mb:.0} MB") } else { format!("{:.1} GB", mb / 1024.0).replace('.', ",") }
}

/// Compatibilidad del procesador según su nombre. Ante la duda devuelve None.
fn cpu_ok(cpu: &str) -> Option<bool> {
    if Regex::new(r"Core\(TM\) (Ultra|[3579] \d{3})|Ryzen AI").unwrap().is_match(cpu) { return Some(true); }
    if let Some(c) = Regex::new(r"i[3579]-(\d{4,5})").unwrap().captures(cpu) {
        let n = &c[1];
        let gen: u32 = if n.len() == 5 || n.starts_with('1') { n[..2].parse().ok()? } else { n[..1].parse().ok()? };
        return match gen { 8.. => Some(true), 7 => None, _ => Some(false) };
    }
    if let Some(c) = Regex::new(r"Ryzen .*?(\d)\d{3}").unwrap().captures(cpu) {
        return match &c[1] { "1" => Some(false), "2" => None, _ => Some(true) };
    }
    None
}

fn build(raw: Raw) -> Sheet {
    let win = raw.parts.iter().find(|p| p.letter.eq_ignore_ascii_case(&raw.windows)).cloned();
    let win_disk = win.as_ref().map(|p| p.disk);
    let mut warnings = Vec::new();
    let mut disks: Vec<Disk> = raw.disks.iter().map(|d| Disk { number: d.number, name: d.name.trim().into(), size: d.size, size_text: size_text(d.size), usb: d.usb, parts: vec![] }).collect();
    for p in &raw.parts {
        let gpt = p.gpt.trim_matches(|c| c == '{' || c == '}').to_ascii_lowercase();
        let same = Some(p.disk) == win_disk;
        let is_win = same && win.as_ref().is_some_and(|w| w.number == p.number);
        let linux = LINUX.contains(&gpt.as_str());
        let letter = p.letter.trim_matches('\0').trim();
        let (name, delete) = if is_win { ("Windows".into(), true) }
            else if gpt == EFI { ("Sistema (EFI)".into(), same && p.system) }
            else if gpt == MSR { ("Reservado (MSR)".into(), same) }
            else if gpt == RECOVERY { ("Recuperación".into(), same) }
            else if linux { ("Linux".to_string(), false) }
            else if same && p.system { ("Reservado para el sistema".into(), true) }
            else if !p.label.is_empty() { (p.label.clone(), false) }
            else { ("Sin nombre".to_string(), false) };
        let name = if is_win && !p.label.is_empty() && !p.label.eq_ignore_ascii_case("windows") { format!("Windows, se llama \"{}\"", p.label) } else { name };
        let encrypted = matches!(p.locked, 1 | 3 | 5 | 6) && disks.iter().any(|d| d.number == p.disk && !d.usb);
        let part = Part { disk: p.disk, number: p.number, name, letter: letter.into(), label: p.label.clone(), size: p.size, size_text: size_text(p.size), delete, encrypted };
        if part.encrypted && !part.delete { warnings.push(format!("{}: está cifrada con BitLocker. Guardá la clave de recuperación fuera de esta PC (aka.ms/myrecoverykey) o no vas a poder abrirla.", part.letter)); }
        if part.name == "Sin nombre" && !letter.is_empty() && disks.iter().any(|d| d.number == p.disk && !d.usb) { warnings.push(format!("{letter}: no tiene nombre. Ponele uno desde el Explorador, así la reconocés en el instalador.")); }
        if linux && same { warnings.push("Hay un Linux en el mismo disco. Si se borra la partición EFI deja de arrancar.".into()); }
        if gpt == EFI && p.system && !same { warnings.push(format!("El arranque de Windows está en otro disco (Unidad {}). No lo desconectes ni lo borres.", p.disk)); }
        if let Some(d) = disks.iter_mut().find(|d| d.number == p.disk) { d.parts.push(part); }
    }
    if win.is_none() { warnings.push("No se pudo ubicar la partición de Windows. No uses esta lista para borrar.".into()); }
    if !raw.uefi { warnings.push("Esta PC arranca en modo BIOS antiguo y el pendrive es UEFI. Hay que activar UEFI en la BIOS, y el disco de Windows puede necesitar convertirse a GPT.".into()); }
    let sizes: Vec<u64> = disks.iter().filter(|d| !d.usb).map(|d| d.size / 1_073_741_824).collect();
    if sizes.iter().enumerate().any(|(i, s)| sizes[..i].contains(s)) { warnings.push("Hay dos discos del mismo tamaño. Desconectá el que no se usa antes de instalar.".into()); }
    warnings.sort(); warnings.dedup();

    let disk_ok = win_disk.and_then(|n| disks.iter().find(|d| d.number == n)).map(|d| d.size >= 64_000_000_000);
    let mem_gb = raw.memory as f64 / 1_073_741_824.0;
    let checks = vec![
        Check { name: "TPM 2.0".into(), ok: Some(raw.tpm2), detail: if raw.tpm2 { "Activo" } else { "No aparece. Puede estar apagado en la BIOS" }.into() },
        Check { name: "Secure Boot".into(), ok: Some(raw.uefi && raw.secure.is_some()), detail: match (raw.uefi, raw.secure) { (true, Some(true)) => "Activo", (true, Some(false)) => "Disponible, pero apagado", _ => "No disponible" }.into() },
        Check { name: "Procesador".into(), ok: cpu_ok(&raw.cpu), detail: raw.cpu.trim().into() },
        Check { name: "Memoria".into(), ok: Some(mem_gb >= 3.7), detail: format!("{mem_gb:.0} GB") },
        Check { name: "Disco".into(), ok: disk_ok, detail: win_disk.and_then(|n| disks.iter().find(|d| d.number == n)).map(|d| d.size_text.clone()).unwrap_or_default() },
    ];
    let win11 = if checks.iter().any(|c| c.ok == Some(false)) { Some(false) } else if checks.iter().all(|c| c.ok == Some(true)) { Some(true) } else { None };
    let mut sheet = Sheet { pc: raw.pc.trim().into(), os: raw.os.trim().into(), activated: raw.activated, disks, checks, win11, warnings, text: String::new(), qr: None };
    sheet.text = to_text(&sheet);
    sheet
}

fn to_text(s: &Sheet) -> String {
    let mut out = format!("MIS DISCOS\n{}\n{}\n", s.pc, s.os);
    for (title, delete) in [("SE BORRA", true), ("NO TOCAR", false)] {
        out.push_str(&format!("\n{title}\n"));
        for d in s.disks.iter().filter(|d| !d.usb) {
            for p in d.parts.iter().filter(|p| p.delete == delete) {
                let letter = if p.letter.is_empty() { String::new() } else { format!(" ({}:)", p.letter) };
                out.push_str(&format!("- Unidad {}: {}{letter}, {}\n", d.number, p.name, p.size_text));
            }
        }
    }
    out.push_str("\nLos números cambian al borrar.\nGuiarse por nombre y tamaño.\n");
    out
}

pub fn read() -> Result<Sheet, String> {
    let script = r#"
$ErrorActionPreference='SilentlyContinue'
$shell = New-Object -ComObject Shell.Application
$vols = @{}; Get-Volume | Where-Object DriveLetter | ForEach-Object { $vols[[string]$_.DriveLetter] = [string]$_.FileSystemLabel }
$disks = @(Get-Disk | Sort-Object Number | ForEach-Object { @{ number=[int]$_.Number; name=[string]$_.FriendlyName; size=[uint64]$_.Size; usb=($_.BusType -eq 'USB') } })
$parts = @(Get-Partition | Sort-Object DiskNumber,Offset | ForEach-Object {
  $l = if ([int][char]$_.DriveLetter) { [string]$_.DriveLetter } else { '' }
  $label = if ($l) { [string]$vols[$l] } else { [string]($_ | Get-Volume).FileSystemLabel }
  $bl = 0; if ($l) { $bl = [int]$shell.NameSpace("${l}:\").Self.ExtendedProperty('System.Volume.BitLockerProtection') }
  @{ disk=[int]$_.DiskNumber; number=[int]$_.PartitionNumber; size=[uint64]$_.Size; letter=$l; label=$label; gpt=[string]$_.GptType; system=[bool]$_.IsSystem; locked=$bl }
})
if (-not $disks.Count -or -not $parts.Count) { throw 'Windows no devolvió la lista de discos.' }
$b = Get-CimInstance Win32_BaseBoard | Select-Object -First 1
$c = Get-CimInstance Win32_ComputerSystem
$tpm = [bool](Get-PnpDevice -Class SecurityDevices -PresentOnly | Where-Object { (@($_.HardwareID) + @($_.CompatibleID)) -match 'MSFT0101' })
$sb = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\SecureBoot\State').UEFISecureBootEnabled
$lic = @(Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationID='55c92734-d682-4d71-983e-d6ec3f16059f' AND PartialProductKey IS NOT NULL" -Property LicenseStatus)
$memory = (Get-CimInstance Win32_PhysicalMemory | Measure-Object Capacity -Sum).Sum; if (-not $memory) { $memory = $c.TotalPhysicalMemory }
@{ windows=$env:SystemDrive.Substring(0,1); disks=$disks; parts=$parts
  pc=("$($b.Manufacturer) $($b.Product)"); os=([string](Get-CimInstance Win32_OperatingSystem).Caption -replace '^Microsoft ','')
  cpu=[string](Get-CimInstance Win32_Processor | Select-Object -First 1).Name; memory=[uint64]$memory
  uefi=($env:firmware_type -eq 'UEFI'); tpm2=$tpm; secure=$(if ($null -eq $sb) { $null } else { [bool]$sb })
  activated=$(if ($lic.Count) { [bool]($lic | Where-Object LicenseStatus -eq 1) } else { $null })
} | ConvertTo-Json -Compress -Depth 4
"#;
    let out = util::run_powershell(script, None)?.require()?;
    let raw: Raw = serde_json::from_str(&out).map_err(|e| format!("No se pudo leer la lista de discos: {e}"))?;
    let mut sheet = build(raw);
    // Texto directo: se lee en el celular sin internet.
    sheet.qr = qrcode::QrCode::with_error_correction_level(sheet.text.as_bytes(), qrcode::EcLevel::L).ok().map(|c| {
        c.render::<qrcode::render::svg::Color>().min_dimensions(180, 180).quiet_zone(true)
            .dark_color(qrcode::render::svg::Color("#000000")).light_color(qrcode::render::svg::Color("#ffffff")).build()
    });
    Ok(sheet)
}

/// Texto para guardar junto al plan. Con BOM y CRLF para que el Bloc de notas lo abra bien en cualquier Windows.
pub fn file_contents(sheet: &Value) -> Option<String> {
    let mut text = sheet["text"].as_str()?.to_string();
    for w in sheet["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str) { text.push_str(&format!("\nOJO: {w}\n")); }
    Some(format!("\u{feff}{}", text.replace('\n', "\r\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(disk: i32, number: u32, gb: f64, letter: &str, label: &str, gpt: &str, system: bool) -> RawPart {
        RawPart { disk, number, size: (gb * 1_073_741_824.0) as u64, letter: letter.into(), label: label.into(), gpt: format!("{{{gpt}}}"), system, locked: 2 }
    }
    const DATA: &str = "ebd0a0a2-b9e5-4433-87c0-68b6b72699c7";
    fn raw(parts: Vec<RawPart>) -> Raw {
        let disk = |number, gb: u64| RawDisk { number, name: "Disco".into(), size: gb << 30, usb: false };
        Raw { windows: "C".into(), disks: vec![disk(0, 120), disk(1, 60)], parts, pc: "PC".into(), os: "Windows 11 Pro".into(), cpu: "AMD Ryzen 7 5800X".into(), memory: 16 << 30, uefi: true, tpm2: true, secure: Some(false), activated: Some(true) }
    }

    #[test]
    fn only_windows_partitions_are_marked_for_deletion() {
        let s = build(raw(vec![part(0, 1, 0.2, "", "", EFI, true), part(0, 2, 0.016, "", "", MSR, false), part(0, 3, 69.0, "C", "", DATA, false), part(0, 4, 0.9, "", "", RECOVERY, false), part(0, 5, 49.8, "D", "Juegos", DATA, false), part(1, 1, 60.0, "E", "Respaldo", DATA, false), part(1, 2, 0.5, "", "", RECOVERY, false)]));
        let del: Vec<_> = s.disks.iter().flat_map(|d| &d.parts).filter(|p| p.delete).map(|p| (p.disk, p.number)).collect();
        assert_eq!(del, [(0, 1), (0, 2), (0, 3), (0, 4)]);
        assert_eq!(s.win11, Some(true));
        assert!(s.warnings.is_empty(), "{:?}", s.warnings);
        assert!(s.text.contains("- Unidad 0: Juegos (D:), 49,8 GB"));
    }

    #[test]
    fn boot_partition_on_another_disk_is_kept_and_warned() {
        let mut data = part(0, 2, 40.0, "D", "", DATA, false);
        data.locked = 1;
        let s = build(raw(vec![part(1, 1, 0.1, "", "", EFI, true), part(0, 1, 70.0, "C", "", DATA, false), data]));
        assert!(!s.disks[1].parts[0].delete);
        assert_eq!(s.warnings.len(), 3, "{:?}", s.warnings);
    }

    #[test]
    fn nothing_is_deleted_when_windows_is_not_found() {
        let s = build(raw(vec![part(0, 1, 0.2, "", "", EFI, true), part(0, 2, 70.0, "", "", DATA, false)]));
        assert!(s.disks.iter().flat_map(|d| &d.parts).all(|p| !p.delete));
        assert!(!s.warnings.is_empty());
    }

    #[test]
    fn cpu_names() {
        for (name, ok) in [("Intel(R) Core(TM) i7-1065G7", Some(true)), ("Intel(R) Core(TM) i5-8250U", Some(true)), ("Intel(R) Core(TM) i5-12400F", Some(true)), ("Intel(R) Core(TM) i7-7700K", None), ("Intel(R) Core(TM) i5-3470", Some(false)), ("Intel(R) Core(TM) Ultra 7 155H", Some(true)), ("AMD Ryzen 5 1600", Some(false)), ("AMD Ryzen 5 2600", None), ("AMD Ryzen 7 PRO 5850U", Some(true)), ("Intel(R) Celeron(R) N4020", None)] {
            assert_eq!(cpu_ok(name), ok, "{name}");
        }
    }
}
