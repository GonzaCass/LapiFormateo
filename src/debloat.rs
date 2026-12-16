use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use winreg::enums::*;
use winreg::RegKey;

use crate::util;

#[derive(Clone, Debug)]
pub struct DebloatRule {
    pub id: &'static str,
    pub group: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub requires_admin: bool,
    pub presets: &'static [&'static str],
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct InboxApp {
    pub label: &'static str,
    pub package: &'static str,
    pub store_id: &'static str,
}

#[derive(Clone, Debug)]
pub struct UserTweak {
    pub id: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub key: &'static str,
    pub name: &'static str,
    pub value: u32,
    pub active: bool,
}

#[derive(Serialize, Deserialize, Default)]
struct SavedReg {
    hive: String,
    path: String,
    name: String,
    prev: Option<u32>,
}

fn journal_path() -> PathBuf {
    util::state_dir().join("debloat-estado.json")
}

fn read_dword(hive: winreg::HKEY, path: &str, name: &str) -> Option<u32> {
    let flags = if hive == HKEY_LOCAL_MACHINE {
        KEY_READ | KEY_WOW64_64KEY
    } else {
        KEY_READ
    };
    RegKey::predef(hive)
        .open_subkey_with_flags(path, flags)
        .ok()
        .and_then(|k| k.get_value::<u32, _>(name).ok())
}

fn apply_reg_batch(rule_id: &str, items: &[(winreg::HKEY, &str, &str, u32)]) -> Result<String, String> {
    let jp = journal_path();
    let mut journal: HashMap<String, Vec<SavedReg>> = fs::read_to_string(&jp)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let entry = journal.entry(rule_id.into()).or_default();

    for &(hive, path, name, value) in items {
        let hive_name = if hive == HKEY_LOCAL_MACHINE { "HKLM" } else { "HKCU" };
        let flags = if hive == HKEY_LOCAL_MACHINE {
            KEY_READ | KEY_WRITE | KEY_WOW64_64KEY
        } else {
            KEY_READ | KEY_WRITE
        };
        let (key, _) = RegKey::predef(hive)
            .create_subkey_with_flags(path, flags)
            .map_err(|e| format!("{hive_name}\\{path}: {e}"))?;
        if !entry.iter().any(|s| s.hive == hive_name && s.path == path && s.name == name) {
            let prev = key.get_value::<u32, _>(name).ok();
            entry.push(SavedReg {
                hive: hive_name.into(),
                path: path.into(),
                name: name.into(),
                prev,
            });
        }
        key.set_value(name, &value)
            .map_err(|e| format!("{hive_name}\\{path}\\{name}: {e}"))?;
    }
    util::write_json_atomic(&jp, &journal)?;
    Ok("aplicado.".into())
}

fn revert_reg_batch(rule_id: &str) -> Result<String, String> {
    let jp = journal_path();
    let mut journal: HashMap<String, Vec<SavedReg>> = fs::read_to_string(&jp)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let Some(saved) = journal.remove(rule_id) else {
        return Ok("sin cambio previo registrado.".into());
    };
    for s in saved {
        let hive = if s.hive == "HKLM" { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER };
        let flags = if hive == HKEY_LOCAL_MACHINE {
            KEY_WRITE | KEY_WOW64_64KEY
        } else {
            KEY_WRITE
        };
        if let Ok(key) = RegKey::predef(hive).open_subkey_with_flags(&s.path, flags) {
            match s.prev {
                Some(v) => { let _ = key.set_value(&s.name, &v); }
                None => { let _ = key.delete_value(&s.name); }
            }
        }
    }
    util::write_json_atomic(&jp, &journal)?;
    Ok("restaurado al valor previo.".into())
}

pub fn rules() -> Vec<DebloatRule> {
    let items: Vec<(&str, &str, &str, &str, bool, &[&str], bool)> = vec![
        ("telemetry-policy", "Telemetría y privacidad", "Desactivar telemetría de Windows", "AllowTelemetry=0 por política y sin avisos de comentarios.", true, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry") == Some(0)),
        ("telemetry-tasks", "Telemetría y privacidad", "Desactivar tareas programadas de telemetría", "CompatTelRunner, ProgramDataUpdater, Consolidator y UsbCeip.", true, &["recommended", "gaming", "privacy"], false),
        ("advertising-id", "Telemetría y privacidad", "Desactivar ID de publicidad y rastreo", "Quita anuncios personalizados y seguimiento de apps en Inicio.", false, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled") == Some(0)),
        ("consumer-features", "Telemetría y privacidad", "Bloquear apps patrocinadas (Consumer Features)", "Impide la instalación automática de juegos/apps promocionales.", true, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableWindowsConsumerFeatures") == Some(1)),
        ("activity-history", "Telemetría y privacidad", "Desactivar historial de actividad en la nube", "Impide enviar el historial de actividad del equipo a Microsoft.", true, &["recommended", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities") == Some(0)),
        ("disable-copilot", "IA y Bloatware", "Desactivar Microsoft Copilot", "Deshabilita Copilot por política de usuario y equipo.", true, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot") == Some(1)),
        ("disable-recall", "IA y Bloatware", "Desactivar Windows Recall (capturas IA)", "Bloquea análisis de pantalla de Recall en Windows 11 24H2+.", true, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis") == Some(1)),
        ("disable-widgets", "IA y Bloatware", "Desactivar Widgets y Noticias", "Quita el panel de Widgets y noticias de la barra de tareas.", true, &["recommended", "gaming"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests") == Some(0)),
        ("disable-bing-search", "IA y Bloatware", "Quitar búsqueda web de Bing en Inicio", "La búsqueda en Inicio muestra solo archivos y apps locales.", false, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_CURRENT_USER, r"SOFTWARE\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions") == Some(1)),
        ("edge-debloat", "IA y Bloatware", "Optimizar Edge (sin 2.º plano ni telemetría)", "Quita Startup Boost, segundo plano, sidebar y compras de Edge.", true, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled") == Some(0)),
        ("ultimate-power", "Rendimiento y gaming", "Activar plan Máximo Rendimiento", "Activa Ultimate Performance para reducir micro-tirones.", true, &["gaming"], false),
        ("game-dvr-full", "Rendimiento y gaming", "Desactivar Xbox Game DVR (sistema)", "Evita caída de FPS y overhead de captura en GPU.", true, &["recommended", "gaming"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR") == Some(0)),
        ("game-mode", "Rendimiento y gaming", "Activar Modo de Juego (Game Mode)", "Prioriza CPU/GPU para juegos y pausa notificaciones.", false, &["recommended", "gaming"],
            read_dword(HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\GameBar", "AutoGameModeEnabled") == Some(1)),
        ("background-apps", "Rendimiento y gaming", "Bloquear apps UWP en segundo plano", "Evita que apps de Store consuman RAM y CPU cerradas.", true, &["gaming"],
            read_dword(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground") == Some(2)),
        ("disable-hibernation", "Rendimiento y gaming", "Desactivar hibernación (libera SSD)", "Elimina hiberfil.sys sin afectar el modo Suspensión.", true, &["gaming"],
            !PathBuf::from(format!("{}hiberfil.sys", util::system_drive_root())).exists()),
        ("svc-diagtrack", "Servicios en segundo plano", "Desactivar servicio de telemetría (DiagTrack)", "Detiene DiagTrack y dmwappushservice (sin afectar Store/WU).", true, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Services\DiagTrack", "Start") == Some(4)),
        ("svc-sysmain", "Servicios en segundo plano", "Desactivar SysMain / Superfetch", "Reduce lecturas/escrituras innecesarias en SSD NVMe.", true, &["gaming"],
            read_dword(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Services\SysMain", "Start") == Some(4)),
        ("svc-wer-maps", "Servicios en segundo plano", "Desactivar Informe de Errores y Mapas", "Deshabilita WerSvc y MapsBroker en segundo plano.", true, &["recommended", "gaming", "privacy"],
            read_dword(HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Services\WerSvc", "Start") == Some(4)),
        ("classic-context-menu", "Interfaz y Explorador", "Menú contextual clásico (Windows 10)", "Muestra todas las opciones del clic derecho directamente.", false, &["recommended", "gaming"],
            RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32").is_ok()),
        ("end-task-taskbar", "Interfaz y Explorador", "Habilitar «Finalizar tarea» en la barra", "Agrega Finalizar tarea al clic derecho en la barra de tareas.", false, &["recommended", "gaming"],
            read_dword(HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask") == Some(1)),
    ];
    items
        .into_iter()
        .map(|(id, group, label, description, requires_admin, presets, active)| DebloatRule {
            id, group, label, description, requires_admin, presets, active,
        })
        .collect()
}

pub fn run_debloat(ids: &[String], revert: bool, log: &dyn Fn(String)) -> usize {
    let mut errors = 0;
    let is_admin = util::is_admin();
    for id in ids {
        let Some(rule) = rules().into_iter().find(|r| r.id == id) else { continue };
        if rule.requires_admin && !is_admin {
            errors += 1;
            log(format!("{} — requiere abrir LapiFormateo como administrador.", rule.label));
            continue;
        }
        let res: Result<String, String> = match rule.id {
            "telemetry-policy" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "DoNotShowFeedbackNotifications", 1),
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0),
                ])
            },
            "advertising-id" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0),
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_TrackProgs", 0),
                ])
            },
            "consumer-features" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableWindowsConsumerFeatures", 1),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableSoftLanding", 1),
                ])
            },
            "activity-history" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", 0),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0),
                ])
            },
            "disable-copilot" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1),
                    (HKEY_CURRENT_USER, r"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1),
                ])
            },
            "disable-recall" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "AllowRecallEnablement", 0),
                ])
            },
            "disable-widgets" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[(HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)])
            },
            "disable-bing-search" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_CURRENT_USER, r"SOFTWARE\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1),
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", 0),
                ])
            },
            "edge-debloat" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled", 0),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled", 0),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Edge", "HubsSidebarEnabled", 0),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Edge", "EdgeShoppingAssistantEnabled", 0),
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Edge", "DiagnosticData", 0),
                ])
            },
            "game-dvr-full" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR", 0),
                    (HKEY_CURRENT_USER, r"System\GameConfigStore", "GameDVR_Enabled", 0),
                ])
            },
            "game-mode" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\GameBar", "AutoGameModeEnabled", 1),
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\GameBar", "AllowAutoGameMode", 1),
                ])
            },
            "background-apps" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[
                    (HKEY_LOCAL_MACHINE, r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground", 2),
                    (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 1),
                ])
            },
            "end-task-taskbar" => if revert { revert_reg_batch(rule.id) } else {
                apply_reg_batch(rule.id, &[(HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", 1)])
            },
            "classic-context-menu" => {
                if revert {
                    let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}");
                    Ok("Menú moderno restaurado.".into())
                } else {
                    RegKey::predef(HKEY_CURRENT_USER)
                        .create_subkey(r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32")
                        .and_then(|(k, _)| k.set_value("", &""))
                        .map(|_| "Menú clásico activado.".into())
                        .map_err(|e| e.to_string())
                }
            }
            "disable-hibernation" => {
                let arg = if revert { "on" } else { "off" };
                util::run_cmd("powercfg.exe", &["/h", arg], None).and_then(|o| o.require()).map(|_| format!("Hibernación {arg}."))
            }
            "ultimate-power" => {
                let script = if revert {
                    "powercfg /setactive 381b4222-f694-41f0-9685-ff5bb260df2e; Write-Output 'Equilibrado restaurado.'"
                } else {
                    "$dup = powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61; if ($dup -match '([0-9a-fA-F-]{36})') { powercfg /setactive $Matches[1]; Write-Output 'Máximo rendimiento activado.' }"
                };
                util::run_powershell(script, None).and_then(|o| o.require())
            }
            "telemetry-tasks" => {
                let action = if revert { "Enable-ScheduledTask" } else { "Disable-ScheduledTask" };
                let script = format!(
                    r#"$tasks = @('\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser','\Microsoft\Windows\Application Experience\ProgramDataUpdater','\Microsoft\Windows\Customer Experience Improvement Program\Consolidator','\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip','\Microsoft\Windows\Autochk\Proxy')
                    $n=0; foreach($t in $tasks){{ $p=Split-Path $t -Parent; if($p -notmatch '\\$'){{$p+='\'}}; $obj=Get-ScheduledTask -TaskPath $p -TaskName (Split-Path $t -Leaf) -ErrorAction SilentlyContinue; if($obj){{ {action} -InputObject $obj | Out-Null; $n++ }} }}; Write-Output "$n tareas actualizadas.""#
                );
                util::run_powershell(&script, None).and_then(|o| o.require())
            }
            "svc-diagtrack" | "svc-sysmain" | "svc-wer-maps" => {
                let svcs = match rule.id {
                    "svc-diagtrack" => "'DiagTrack','dmwappushservice'",
                    "svc-sysmain" => "'SysMain'",
                    _ => "'WerSvc','MapsBroker'",
                };
                let script = if revert {
                    format!("foreach($s in @({svcs})){{ Set-Service $s -StartupType Automatic -ErrorAction SilentlyContinue; Start-Service $s -ErrorAction SilentlyContinue }}; Write-Output 'Servicio(s) restaurados.'")
                } else {
                    format!("foreach($s in @({svcs})){{ Stop-Service $s -Force -ErrorAction SilentlyContinue; Set-Service $s -StartupType Disabled -ErrorAction SilentlyContinue }}; Write-Output 'Servicio(s) desactivados.'")
                };
                util::run_powershell(&script, None).and_then(|o| o.require())
            }
            _ => Ok("sin acción.".into()),
        };
        match res {
            Ok(msg) => log(format!("{} · {msg}", rule.label)),
            Err(e) => {
                errors += 1;
                log(format!("{} — {e}", rule.label));
            }
        }
    }
    errors
}

pub fn create_restore_point(log: &dyn Fn(String)) -> Result<String, String> {
    if !util::is_admin() {
        return Err("Crear un punto de restauración requiere permisos de administrador.".into());
    }
    log("Creando punto de restauración del sistema…".into());
    let script = r#"
Enable-ComputerRestore -Drive "$($env:SystemDrive)\" -ErrorAction SilentlyContinue
Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore' -Name 'SystemRestorePointCreationFrequency' -Type DWord -Value 0 -ErrorAction SilentlyContinue
Checkpoint-Computer -Description 'LapiFormateo Debloat' -RestorePointType 'MODIFY_SETTINGS'
Write-Output 'Punto de restauración creado correctamente.'
"#;
    let out = util::run_powershell(script, None)?.require()?;
    log(out.clone());
    Ok(out)
}

pub fn inbox_apps() -> Vec<InboxApp> {
    vec![
        InboxApp { label: "Clipchamp", package: "Clipchamp.Clipchamp", store_id: "9P1J8S7CCWWT" },
        InboxApp { label: "Microsoft News", package: "Microsoft.BingNews", store_id: "9WZDNCRFHVFW" },
        InboxApp { label: "Microsoft Weather", package: "Microsoft.BingWeather", store_id: "9WZDNCRFJ3Q2" },
        InboxApp { label: "Colección de Solitario", package: "Microsoft.MicrosoftSolitaireCollection", store_id: "9WZDNCRFHWD2" },
        InboxApp { label: "Centro de opiniones", package: "Microsoft.WindowsFeedbackHub", store_id: "9NBLGGH4R32N" },
        InboxApp { label: "Microsoft To Do", package: "Microsoft.Todos", store_id: "9NBLGGH5R558" },
        InboxApp { label: "Outlook nuevo", package: "Microsoft.OutlookForWindows", store_id: "9NRX63209R7B" },
        InboxApp { label: "Xbox", package: "Microsoft.GamingApp", store_id: "9MV0B5HZVK9Z" },
        InboxApp { label: "Xbox Game Bar", package: "Microsoft.XboxGamingOverlay", store_id: "9NZKPSTSNW4P" },
        InboxApp { label: "Enlace Móvil", package: "Microsoft.YourPhone", store_id: "9NMPJ99VJBWV" },
        InboxApp { label: "Mapas de Windows", package: "Microsoft.WindowsMaps", store_id: "9WZDNCRDTBVB" },
        InboxApp { label: "Grabadora de sonido", package: "Microsoft.WindowsSoundRecorder", store_id: "9WZDNCRFHWKN" },
        InboxApp { label: "Microsoft Copilot", package: "Microsoft.Copilot", store_id: "9NHT9RB2F4HD" },
        InboxApp { label: "Microsoft Teams", package: "MSTeams", store_id: "XP8BT8DW290MPQ" },
        InboxApp { label: "Microsoft 365 (Office Hub)", package: "Microsoft.MicrosoftOfficeHub", store_id: "9WZDNCRD29V9" },
        InboxApp { label: "Obtener ayuda", package: "Microsoft.GetHelp", store_id: "9PKDZBMV1H3T" },
        InboxApp { label: "Sugerencias (Get Started)", package: "Microsoft.Getstarted", store_id: "9WZDNCRFHV4N" },
        InboxApp { label: "Asistencia rápida", package: "MicrosoftCorporationII.QuickAssist", store_id: "9P7BP5VNWKX5" },
        InboxApp { label: "Power Automate", package: "Microsoft.PowerAutomateDesktop", store_id: "9NFTCH6J7FHV" },
        InboxApp { label: "Contactos (People)", package: "Microsoft.People", store_id: "9NBLGGH10PG8" },
        InboxApp { label: "Películas y TV", package: "Microsoft.ZuneVideo", store_id: "9WZDNCRFJ3P2" },
        InboxApp { label: "Notas rápidas", package: "Microsoft.MicrosoftStickyNotes", store_id: "9NBLGGH4QGHW" },
        InboxApp { label: "Bing Search", package: "Microsoft.BingSearch", store_id: "9NZBF4GT040C" },
        InboxApp { label: "Microsoft Family", package: "MicrosoftCorporationII.MicrosoftFamily", store_id: "9PDMP7099312" },
    ]
}

pub fn installed_inbox_apps() -> Result<HashSet<String>, String> {
    let out = util::run_powershell(
        "ConvertTo-Json -InputObject @(Get-AppxPackage | ForEach-Object { $_.Name }) -Compress",
        None,
    )?
    .require()?;
    let list: Vec<String> = serde_json::from_str(&out).unwrap_or_default();
    Ok(list.into_iter().map(|s| s.to_ascii_lowercase()).collect())
}

pub fn remove_inbox_apps(pkgs: &[String], log: &dyn Fn(String)) -> usize {
    let mut errors = 0;
    for pkg in pkgs {
        let mut env = HashMap::new();
        env.insert("POSTFORMATEO_PACKAGE".into(), pkg.clone());
        let res = util::run_powershell(
            "$items=@(Get-AppxPackage -Name $env:POSTFORMATEO_PACKAGE | Where-Object Name -eq $env:POSTFORMATEO_PACKAGE); foreach($i in $items){Remove-AppxPackage -Package $i.PackageFullName -ErrorAction Stop}; $items.Count",
            Some(&env),
        );
        match res.and_then(|o| o.require()) {
            Ok(c) => log(format!("{pkg} · {}", if c == "0" { "no estaba instalada." } else { "desinstalada." })),
            Err(e) => {
                errors += 1;
                log(format!("{pkg} — {e}"));
            }
        }
    }
    errors
}

pub fn user_tweaks() -> Vec<UserTweak> {
    let explorer = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    let cdm = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
    let dvr = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
    let items = vec![
        ("HideFileExt", "Mostrar extensiones de archivo", "Muestra sufijos como .zip o .exe en el Explorador.", explorer, "HideFileExt", 0),
        ("Hidden", "Mostrar archivos ocultos", "Hace visibles los archivos ocultos normales.", explorer, "Hidden", 1),
        ("ShowSyncProviderNotifications", "Ocultar avisos de sincronización", "Quita banners de OneDrive en el Explorador.", explorer, "ShowSyncProviderNotifications", 0),
        ("SubscribedContent-338389Enabled", "Quitar sugerencias de Windows", "Reduce notificaciones y consejos del sistema.", cdm, "SubscribedContent-338389Enabled", 0),
        ("SubscribedContent-310093Enabled", "Quitar pantalla de bienvenida", "Evita pantallas promocionales tras actualizar.", cdm, "SubscribedContent-310093Enabled", 0),
        ("HistoricalCaptureEnabled", "Desactivar captura en 2.º plano", "Desactiva la grabación continua de Game DVR.", dvr, "HistoricalCaptureEnabled", 0),
    ];
    items
        .into_iter()
        .map(|(id, label, description, key, name, value)| {
            let active = read_dword(HKEY_CURRENT_USER, key, name) == Some(value);
            UserTweak { id, label, description, key, name, value, active }
        })
        .collect()
}

pub fn apply_user_tweaks(ids: &[String], revert: bool, log: &dyn Fn(String)) -> usize {
    let mut errors = 0;
    for t in user_tweaks() {
        if !ids.iter().any(|i| i == t.id) {
            continue;
        }
        let rule_key = format!("tweak-{}", t.id);
        let res = if revert {
            revert_reg_batch(&rule_key)
        } else {
            apply_reg_batch(&rule_key, &[(HKEY_CURRENT_USER, t.key, t.name, t.value)])
        };
        match res {
            Ok(msg) => log(format!("{} · {msg}", t.label)),
            Err(e) => {
                errors += 1;
                log(format!("{} — {e}", t.label));
            }
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debloat_rules_presets_and_tweaks_are_consistent() {
        let all = rules();
        assert_eq!(all.len(), 20);
        let rec = all.iter().filter(|r| r.presets.contains(&"recommended")).count();
        let gam = all.iter().filter(|r| r.presets.contains(&"gaming")).count();
        let pri = all.iter().filter(|r| r.presets.contains(&"privacy")).count();
        assert_eq!(rec, 16);
        assert_eq!(gam, 19);
        assert_eq!(pri, 11);

        let mut ids = HashSet::new();
        for r in &all {
            assert!(ids.insert(r.id), "Regla duplicada: {}", r.id);
        }
        assert_eq!(inbox_apps().len(), 24);
        assert_eq!(user_tweaks().len(), 6);
    }
}
