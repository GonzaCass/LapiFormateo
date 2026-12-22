use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::discovery;
use crate::util;

pub const MANIFEST: &str = "respaldo.json";

#[derive(Clone, Debug)]
pub enum FilterKind {
    All,
    LocalAi,
    Chromium,
    Firefox,
    Entries(&'static [&'static str]),
}

impl FilterKind {
    pub fn matches(&self, rel: &str, is_dir: bool) -> bool {
        let parts: Vec<&str> = rel.split('\\').collect();
        match self {
            FilterKind::All => true,
            FilterKind::LocalAi => {
                !parts.iter().any(|p| p.eq_ignore_ascii_case("logs"))
                    && (is_dir || !rel.to_ascii_lowercase().ends_with(".gguf"))
            }
            FilterKind::Chromium => {
                let first = parts.first().copied().unwrap_or("");
                if !first.eq_ignore_ascii_case("Default")
                    && !first.to_ascii_lowercase().starts_with("profile ")
                {
                    return false;
                }
                if parts.len() == 1 {
                    return is_dir;
                }
                const KEEP: &[&str] = &[
                    "Bookmarks",
                    "Bookmarks.bak",
                    "Preferences",
                    "History",
                    "History-wal",
                    "History-shm",
                    "Favicons",
                    "Extensions",
                    "Custom Dictionary.txt",
                ];
                KEEP.iter().any(|k| k.eq_ignore_ascii_case(parts[1]))
            }
            FilterKind::Firefox => {
                if parts.len() == 1 {
                    return (is_dir && parts[0].eq_ignore_ascii_case("Profiles"))
                        || (!is_dir
                            && (parts[0].eq_ignore_ascii_case("profiles.ini")
                                || parts[0].eq_ignore_ascii_case("installs.ini")));
                }
                if parts.len() == 2 {
                    return is_dir;
                }
                const KEEP: &[&str] = &[
                    "prefs.js",
                    "user.js",
                    "places.sqlite",
                    "places.sqlite-wal",
                    "places.sqlite-shm",
                    "favicons.sqlite",
                    "bookmarkbackups",
                    "containers.json",
                    "search.json.mozlz4",
                    "extensions",
                    "chrome",
                ];
                KEEP.iter().any(|k| k.eq_ignore_ascii_case(parts[2]))
            }
            FilterKind::Entries(list) => {
                let first = parts.first().copied().unwrap_or("");
                list.iter().any(|k| k.eq_ignore_ascii_case(first))
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct BackupTarget {
    pub id: String,
    pub group: String,
    pub label: String,
    pub path: PathBuf,
    pub filter: FilterKind,
    pub custom: bool,
    pub present: bool,
    pub running: Vec<String>,
    pub drive: String,
    pub on_system_drive: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedTarget {
    #[serde(alias = "Id")]
    pub id: String,
    #[serde(alias = "Group")]
    pub group: String,
    #[serde(alias = "Label")]
    pub label: String,
    #[serde(alias = "OriginalPath")]
    pub original_path: String,
    #[serde(alias = "Custom")]
    pub custom: bool,
    #[serde(alias = "Directory")]
    pub directory: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedFile {
    #[serde(alias = "Target")]
    pub target: String,
    #[serde(alias = "Relative")]
    pub relative: String,
    #[serde(alias = "Length")]
    pub length: u64,
    #[serde(alias = "Sha256")]
    pub sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedFolder {
    #[serde(alias = "Target")]
    pub target: String,
    #[serde(alias = "Relative")]
    pub relative: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    #[serde(alias = "Version")]
    pub version: i32,
    #[serde(alias = "Created")]
    pub created: String,
    #[serde(alias = "Targets")]
    pub targets: Vec<SavedTarget>,
    #[serde(alias = "Files")]
    pub files: Vec<SavedFile>,
    #[serde(alias = "Folders")]
    pub folders: Vec<SavedFolder>,
    #[serde(alias = "Issues")]
    pub issues: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct LoadedSnapshot {
    pub root: PathBuf,
    pub snapshot: Snapshot,
    pub destinations: HashMap<String, String>,
    pub file_counts: HashMap<String, usize>,
}

fn process_map(id: &str) -> &'static [&'static str] {
    match id {
        "lmstudio" | "lmstudio-legacy" | "lmstudio-presets" => &["lm studio"],
        "jan-roaming" | "jan-user" => &["jan"],
        "gpt4all" | "gpt4all-settings" => &["chat", "gpt4all"],
        "chatbox" => &["chatbox"],
        "anythingllm" => &["anythingllm"],
        "codex" => &["codex", "chatgpt"],
        "claude" | "claude-settings" => &["claude"],
        "claude-desktop" => &["claude"],
        "chrome" => &["chrome"],
        "edge" => &["msedge"],
        "brave" => &["brave"],
        "vivaldi" => &["vivaldi"],
        "firefox" => &["firefox"],
        "hyperhdr" | "hyperhdr-legacy" => &["hyperhdr"],
        "notepadpp" => &["notepad++"],
        "mremoteng" => &["mremoteng"],
        "vlc" => &["vlc"],
        "mobaxterm" | "mobaxterm-docs" => &["mobaxterm"],
        "obsidian" => &["obsidian"],
        "vscode" => &["code"],
        "antigravity" => &["antigravity"],
        "obs" => &["obs64", "obs32"],
        "streamlabs" => &["streamlabs desktop", "streamlabs obs"],
        "bambustudio" => &["bambu-studio"],
        "orcaslicer" => &["orca-slicer"],
        "cura" => &["ultimaker-cura", "cura"],
        "prusaslicer" => &["prusa-slicer"],
        "flstudio" => &["fl64", "fl"],
        "reaper" => &["reaper"],
        "audacity" => &["audacity"],
        "clonehero-docs" | "clonehero-local" => &["clone hero"],
        "osu" | "osu-lazer" => &["osu!"],
        "hyte-nexus" => &["hyte nexus", "nexus"],
        "logitech-ghub" => &["lghub", "lghub_agent"],
        "logi-options" => &["logioptionsplus"],
        "corsair-icue5" | "corsair-icue4" => &["icue"],
        "razer-synapse" => &["razer synapse 3", "razerappengine"],
        "steelseries-gg" => &["steelseriesgg", "steelseriessonar"],
        "elgato-streamdeck" => &["streamdeck"],
        "elgato-wavelink" => &["wavelink"],
        "nvidia-broadcast" => &["nvidia broadcast"],
        "fxsound" => &["fxsound"],
        "qbittorrent" => &["qbittorrent"],
        "deluge" => &["deluge"],
        "steam-userdata" => &["steam"],
        "dbeaver" => &["dbeaver"],
        "postman" => &["postman"],
        "bruno" => &["bruno"],
        "powertoys" => &["powertoys"],
        "sharex" => &["sharex"],
        "everything" => &["everything"],
        _ => &[],
    }
}

pub fn catalog(custom_targets: &[BackupTarget]) -> Vec<BackupTarget> {
    let home = util::user_home();
    let roaming = util::roaming();
    let local = util::local_appdata();
    let prog_data = util::program_data();
    let prog_files = util::program_files();
    let docs = discovery::documents_dir();
    let running_procs = util::running_processes();

    let codex_home = std::env::var("CODEX_HOME")
        .ok()
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| home.join(".codex"));

    let mut list: Vec<(&str, &str, &str, PathBuf, FilterKind, bool)> = vec![
        // IA local
        ("lmstudio", "IA local", "LM Studio · conversaciones", home.join(r".lmstudio\conversations"), FilterKind::All, false),
        ("lmstudio-legacy", "IA local", "LM Studio · chats anteriores", home.join(r".cache\lm-studio\conversations"), FilterKind::All, false),
        ("lmstudio-presets", "IA local", "LM Studio · presets", home.join(r".lmstudio\config-presets"), FilterKind::All, false),
        ("jan-roaming", "IA local", "Jan · datos de usuario", roaming.join(r"Jan\data"), FilterKind::LocalAi, false),
        ("jan-user", "IA local", "Jan · datos anteriores", home.join("jan"), FilterKind::LocalAi, false),
        ("gpt4all", "IA local", "GPT4All · chats locales", local.join(r"nomic.ai\GPT4All"), FilterKind::LocalAi, false),
        ("gpt4all-settings", "IA local", "GPT4All · configuraciones", roaming.join("nomic.ai"), FilterKind::All, false),
        ("ollama-history", "IA local", "Ollama CLI · historial", home.join(r".ollama\history"), FilterKind::All, false),
        ("chatbox", "IA local", "Chatbox · datos de usuario", roaming.join("Chatbox"), FilterKind::Entries(&["Local Storage", "IndexedDB", "config.json", "data"]), false),
        ("anythingllm", "IA local", "AnythingLLM Desktop · chats y ajustes", roaming.join(r"anythingllm-desktop\storage"), FilterKind::LocalAi, false),
        ("openwebui", "IA local", "Open WebUI · datos locales", home.join(r".open-webui\data"), FilterKind::All, true),
        // IA y editores
        ("codex", "IA y editores", "Codex · sesiones, config y skills", codex_home, FilterKind::Entries(&["sessions", "archived_sessions", "history.jsonl", "config.toml", "AGENTS.md", "skills", "rules", "memories"]), false),
        ("claude", "IA y editores", "Claude Code · historial y proyectos", home.join(".claude"), FilterKind::Entries(&["history.jsonl", "projects", "settings.json", "CLAUDE.md", "skills", "commands", "agents"]), false),
        ("claude-settings", "IA y editores", "Claude Code · configuración local", home.join(".claude.json"), FilterKind::All, false),
        ("claude-desktop", "IA y editores", "Claude Desktop · configuración", roaming.join(r"Claude\claude_desktop_config.json"), FilterKind::All, false),
        ("vscode", "IA y editores", "VS Code · usuario, snippets y perfiles", roaming.join(r"Code\User"), FilterKind::Entries(&["settings.json", "keybindings.json", "snippets", "profiles", "tasks.json"]), false),
        ("antigravity", "IA y editores", "Antigravity · preferencias del editor", roaming.join(r"Antigravity\User"), FilterKind::Entries(&["settings.json", "keybindings.json", "snippets", "profiles", "tasks.json"]), false),
        // Navegadores
        ("chrome", "Navegadores", "Chrome · marcadores, historial y extensiones", local.join(r"Google\Chrome\User Data"), FilterKind::Chromium, false),
        ("edge", "Navegadores", "Edge · marcadores, historial y extensiones", local.join(r"Microsoft\Edge\User Data"), FilterKind::Chromium, false),
        ("brave", "Navegadores", "Brave · marcadores, historial y extensiones", local.join(r"BraveSoftware\Brave-Browser\User Data"), FilterKind::Chromium, false),
        ("vivaldi", "Navegadores", "Vivaldi · marcadores, historial y extensiones", local.join(r"Vivaldi\User Data"), FilterKind::Chromium, false),
        ("firefox", "Navegadores", "Firefox · perfiles, marcadores y ajustes", roaming.join(r"Mozilla\Firefox"), FilterKind::Firefox, false),
        // Configuraciones
        ("hyperhdr", "Configuraciones", "HyperHDR · datos locales actuales", local.join("HyperHDR"), FilterKind::All, false),
        ("hyperhdr-legacy", "Configuraciones", "HyperHDR · carpeta .hyperhdr", home.join(".hyperhdr"), FilterKind::All, false),
        ("notepadpp", "Configuraciones", "Notepad++ · ajustes y pestañas", roaming.join("Notepad++"), FilterKind::All, false),
        ("mremoteng", "Configuraciones", "mRemoteNG · conexiones y ajustes", roaming.join("mRemoteNG"), FilterKind::All, false),
        ("mobaxterm", "Configuraciones", "MobaXterm · configuración", roaming.join(r"MobaXterm\MobaXterm.ini"), FilterKind::All, false),
        ("mobaxterm-docs", "Configuraciones", "MobaXterm · configuración en Documentos", docs.join(r"MobaXterm\MobaXterm.ini"), FilterKind::All, false),
        ("obsidian", "Configuraciones", "Obsidian · registro de bóvedas", roaming.join("obsidian"), FilterKind::Entries(&["obsidian.json", "Preferences"]), false),
        ("vlc", "Configuraciones", "VLC · preferencias", roaming.join("vlc"), FilterKind::All, false),
        // Streaming y diseño
        ("obs", "Streaming y diseño", "OBS Studio · escenas, perfiles y plugins", roaming.join("obs-studio"), FilterKind::All, false),
        ("streamlabs", "Streaming y diseño", "Streamlabs Desktop · escenas y ajustes", roaming.join("slobs-client"), FilterKind::All, false),
        ("adobe-roaming", "Streaming y diseño", "Adobe · preferencias y presets", roaming.join("Adobe"), FilterKind::All, false),
        ("adobe-docs", "Streaming y diseño", "Adobe · perfiles y proyectos (Documentos)", docs.join("Adobe"), FilterKind::All, false),
        // Impresión 3D
        ("bambustudio", "Impresión 3D", "Bambu Studio · impresoras y filamentos", roaming.join("BambuStudio"), FilterKind::All, false),
        ("orcaslicer", "Impresión 3D", "OrcaSlicer · impresoras y filamentos", roaming.join("OrcaSlicer"), FilterKind::All, false),
        ("cura", "Impresión 3D", "UltiMaker Cura · perfiles y plugins", roaming.join("cura"), FilterKind::All, false),
        ("prusaslicer", "Impresión 3D", "PrusaSlicer · perfiles de impresión", roaming.join("PrusaSlicer"), FilterKind::All, false),
        // Música y audio
        ("flstudio", "Música y audio", "FL Studio · proyectos y presets", docs.join("Image-Line"), FilterKind::All, false),
        ("ableton", "Música y audio", "Ableton Live · preferencias", roaming.join("Ableton"), FilterKind::All, false),
        ("ableton-lib", "Música y audio", "Ableton Live · User Library", docs.join("Ableton"), FilterKind::All, false),
        ("reaper", "Música y audio", "REAPER · configuración y presets", roaming.join("REAPER"), FilterKind::All, false),
        ("audacity", "Música y audio", "Audacity · ajustes y macros", roaming.join("audacity"), FilterKind::All, false),
        ("voicemeeter", "Música y audio", "Voicemeeter · perfiles (Documentos)", docs.join("Voicemeeter"), FilterKind::All, false),
        ("voicemeeter-xml", "Música y audio", "Voicemeeter · config predeterminada", roaming.join("VoiceMeeterDefault.xml"), FilterKind::All, false),
        ("equalizer-apo", "Música y audio", "Equalizer APO / Peace EQ · perfiles", prog_files.join(r"EqualizerAPO\config"), FilterKind::All, false),
        ("nvidia-broadcast", "Música y audio", "NVIDIA Broadcast · ajustes de mic/cámara", local.join(r"NVIDIA Corporation\NVIDIA Broadcast"), FilterKind::All, false),
        ("elgato-wavelink", "Música y audio", "Elgato Wave Link · mixer y filtros", roaming.join(r"Elgato\WaveLink"), FilterKind::All, false),
        ("fxsound", "Música y audio", "FxSound · ecualizador y presets", roaming.join("FxSound"), FilterKind::All, false),
        ("krisp", "Música y audio", "Krisp · reducción de ruido", local.join("Krisp"), FilterKind::All, false),
        // Periféricos y RGB
        ("hyte-nexus", "Periféricos y RGB", "HYTE Nexus · canvas, fondos y ajustes", roaming.join("HYTE Nexus"), FilterKind::Entries(&["bgs", "canvas", "user-media", "Local Storage", "IndexedDB", "config.json", "Preferences", "screentime.db", "discord-oauth-tokens.json", "steam-api-keys.json"]), false),
        ("logitech-ghub", "Periféricos y RGB", "Logitech G HUB · perfiles y macros", local.join("LGHUB"), FilterKind::Entries(&["settings.db", "settings.json", "scripts", "icon_cache"]), false),
        ("logi-options", "Periféricos y RGB", "Logi Options+ · perfiles", local.join("LogiOptionsPlus"), FilterKind::Entries(&["settings.db", "settings.json", "macros"]), false),
        ("corsair-icue5", "Periféricos y RGB", "Corsair iCUE 5 · perfiles RGB y curvas", roaming.join(r"Corsair\CUE5"), FilterKind::All, false),
        ("corsair-icue4", "Periféricos y RGB", "Corsair iCUE 4 · perfiles", roaming.join(r"Corsair\CUE"), FilterKind::All, false),
        ("razer-synapse", "Periféricos y RGB", "Razer Synapse · perfiles locales", local.join(r"Razer\Synapse3"), FilterKind::All, false),
        ("hyperx-ngenuity", "Periféricos y RGB", "HyperX NGENUITY · perfiles", local.join(r"Packages\33C30B79.HyperXNGenuity_0a78dr3hq0pvt\LocalState"), FilterKind::All, false),
        ("steelseries-gg", "Periféricos y RGB", "SteelSeries GG y Sonar · perfiles y mixer", prog_data.join(r"SteelSeries\GG\db"), FilterKind::All, false),
        ("elgato-streamdeck", "Periféricos y RGB", "Elgato Stream Deck · perfiles e íconos", roaming.join(r"Elgato\StreamDeck"), FilterKind::All, false),
        ("openrgb", "Periféricos y RGB", "OpenRGB · perfiles de iluminación", roaming.join("OpenRGB"), FilterKind::All, false),
        // Juegos de ritmo
        ("clonehero-docs", "Juegos de ritmo", "Clone Hero · packs de canciones y perfiles", docs.join("Clone Hero"), FilterKind::All, false),
        ("clonehero-local", "Juegos de ritmo", "Clone Hero · puntajes y config", home.join(r"AppData\LocalLow\srylain Inc_\Clone Hero"), FilterKind::All, false),
        ("osu", "Juegos de ritmo", "osu! · Songs, Skins y puntajes", local.join("osu!"), FilterKind::Entries(&["Songs", "Skins", "scores.db", "collection.db", "osu!.db", "Replays"]), false),
        ("osu-lazer", "Juegos de ritmo", "osu!lazer · beatmaps y skins", roaming.join("osu"), FilterKind::All, false),
        ("yarg", "Juegos de ritmo", "YARG · perfiles y configuración", home.join(r"AppData\LocalLow\YARC\YARG"), FilterKind::All, false),
        // Desarrollo y credenciales
        ("ssh-keys", "Desarrollo y credenciales", "SSH · claves privadas y config (~/.ssh)", home.join(".ssh"), FilterKind::All, false),
        ("git-config", "Desarrollo y credenciales", "Git · configuración global (.gitconfig)", home.join(".gitconfig"), FilterKind::All, false),
        ("wsl-config", "Desarrollo y credenciales", "WSL · configuración (.wslconfig)", home.join(".wslconfig"), FilterKind::All, false),
        ("windows-terminal", "Desarrollo y credenciales", "Windows Terminal · perfiles y temas", local.join(r"Packages\Microsoft.WindowsTerminal_8wekyb3d8bbwe\LocalState\settings.json"), FilterKind::All, false),
        ("pwsh-profile", "Desarrollo y credenciales", "PowerShell 7 · perfiles y módulos", docs.join("PowerShell"), FilterKind::All, false),
        ("winps-profile", "Desarrollo y credenciales", "Windows PowerShell · perfiles", docs.join("WindowsPowerShell"), FilterKind::All, false),
        ("dbeaver", "Desarrollo y credenciales", "DBeaver · conexiones y scripts", roaming.join(r"DBeaverData\workspace6"), FilterKind::All, false),
        ("bruno", "Desarrollo y credenciales", "Bruno · colecciones y preferencias", roaming.join("bruno"), FilterKind::All, false),
        ("postman", "Desarrollo y credenciales", "Postman · datos y ajustes locales", roaming.join("Postman"), FilterKind::Entries(&["storage", "Partitions", "Preferences"]), false),
        ("winscp", "Desarrollo y credenciales", "WinSCP · sitios y configuración", roaming.join("WinSCP.ini"), FilterKind::All, false),
        ("filezilla", "Desarrollo y credenciales", "FileZilla · gestor de sitios", roaming.join("FileZilla"), FilterKind::All, false),
        ("wireguard", "Desarrollo y credenciales", "WireGuard · túneles y configuraciones", prog_files.join(r"WireGuard\Data\Configurations"), FilterKind::All, false),
        ("docker-config", "Desarrollo y credenciales", "Docker · config.json", home.join(r".docker\config.json"), FilterKind::All, false),
        ("hosts-file", "Desarrollo y credenciales", "Windows · archivo hosts de red", PathBuf::from(r"C:\Windows\System32\drivers\etc\hosts"), FilterKind::All, false),
        // Juegos y emuladores
        ("steam-userdata", "Juegos y emuladores", "Steam · userdata (configs locales y capturas)", PathBuf::from(r"C:\Program Files (x86)\Steam\userdata"), FilterKind::All, false),
        ("minecraft", "Juegos y emuladores", "Minecraft · mundos, opciones y servidores", roaming.join(".minecraft"), FilterKind::Entries(&["saves", "options.txt", "servers.dat", "resourcepacks", "shaderpacks", "screenshots"]), false),
        ("playnite", "Juegos y emuladores", "Playnite · biblioteca y ajustes", roaming.join("Playnite"), FilterKind::Entries(&["library", "config.json", "extensions.yaml"]), false),
        ("retroarch", "Juegos y emuladores", "RetroArch · partidas, estados y config", roaming.join("RetroArch"), FilterKind::Entries(&["saves", "states", "playlists", "retroarch.cfg"]), false),
        // Utilidades y sistema
        ("powertoys", "Utilidades y sistema", "Microsoft PowerToys · atajos y zonas", local.join(r"Microsoft\PowerToys"), FilterKind::All, false),
        ("sharex", "Utilidades y sistema", "ShareX · capturas y flujos de trabajo", docs.join("ShareX"), FilterKind::Entries(&["ApplicationConfig.json", "HotkeysConfig.json", "UploadersConfig.json"]), false),
        ("everything", "Utilidades y sistema", "Everything · filtros y marcadores", roaming.join("Everything"), FilterKind::All, false),
        ("qbittorrent", "Utilidades y sistema", "qBittorrent · configuración y categorías", roaming.join("qBittorrent"), FilterKind::All, false),
        ("deluge", "Utilidades y sistema", "Deluge · configuración y torrents", roaming.join("deluge"), FilterKind::All, false),
        ("jdownloader", "Utilidades y sistema", "JDownloader 2 · cuentas y configuración", local.join(r"JDownloader 2.0\cfg"), FilterKind::All, false),
        ("user-fonts", "Utilidades y sistema", "Fuentes tipográficas instaladas del usuario", local.join(r"Microsoft\Windows\Fonts"), FilterKind::All, false),
        ("formportal", "Utilidades y sistema", "FormPortal / FormAI · configuración local", roaming.join("studio.formai.portal"), FilterKind::All, false),
        // Archivos personales
        ("savedgames", "Archivos personales", "Juegos guardados de Windows", discovery::saved_games_dir(), FilterKind::All, false),
    ];

    let sys_root = discovery::drive_root_of(Path::new(&util::system_drive_root()));
    let mut out: Vec<BackupTarget> = list
        .drain(..)
        .map(|(id, group, label, path, filter, custom)| {
            let present = path.exists();
            let running = process_map(id)
                .iter()
                .filter(|p| running_procs.contains(**p))
                .map(|s| s.to_string())
                .collect();
            let drive = discovery::drive_root_of(&path);
            let on_system_drive = drive.is_empty() || drive.eq_ignore_ascii_case(&sys_root);
            BackupTarget {
                id: id.into(),
                group: group.into(),
                label: label.into(),
                path,
                filter,
                custom,
                present,
                running,
                drive,
                on_system_drive,
            }
        })
        .collect();

    for f in discovery::inspect_user_folders() {
        out.push(BackupTarget {
            id: f.key,
            group: "Archivos personales".into(),
            label: f.label,
            path: f.current.clone(),
            filter: FilterKind::All,
            custom: false,
            present: f.current.exists(),
            running: vec![],
            drive: f.drive,
            on_system_drive: f.on_system_drive,
        });
    }

    for c in custom_targets {
        let mut item = c.clone();
        item.present = item.path.exists();
        item.drive = discovery::drive_root_of(&item.path);
        item.on_system_drive = item.drive.is_empty() || item.drive.eq_ignore_ascii_case(&sys_root);
        out.push(item);
    }
    out
}

pub fn create_backup(
    base_dir: &Path,
    targets: &[BackupTarget],
    skip: Option<&Path>,
    log: &dyn Fn(String),
    cancel: &AtomicBool,
) -> Result<(PathBuf, usize), String> {
    let stamp = Utc::now().format("%Y-%m-%d_%H-%M-%S");
    let short_id = &Uuid::new_v4().simple().to_string()[..8];
    let root = base_dir.join(format!("LapiFormateo-{stamp}-{short_id}"));
    fs::create_dir_all(&root).map_err(|e| e.to_string())?;
    log(format!("Carpeta del respaldo: {}", root.display()));

    let mut snap = Snapshot {
        version: 1,
        created: Utc::now().to_rfc3339(),
        targets: vec![],
        files: vec![],
        folders: vec![],
        issues: vec![],
    };

    for target in targets {
        if cancel.load(Ordering::Relaxed) {
            return Err("Operación cancelada.".into());
        }
        log(format!("Respaldando {}", target.label));
        if !target.path.exists() {
            let msg = format!("{} — la ruta ya no existe.", target.label);
            snap.issues.push(msg.clone());
            log(msg);
            continue;
        }
        if util::path_inside(&target.path, &root) {
            let msg = format!("{} — el destino quedaría dentro del origen.", target.label);
            snap.issues.push(msg.clone());
            log(msg);
            continue;
        }
        let is_dir = target.path.is_dir();
        let data_dir = util::safe_child(&root.join("datos"), &target.id)?;
        fs::create_dir_all(&data_dir).map_err(|e| e.to_string())?;
        snap.targets.push(SavedTarget {
            id: target.id.clone(),
            group: target.group.clone(),
            label: target.label.clone(),
            original_path: target.path.to_string_lossy().into_owned(),
            custom: target.custom,
            directory: is_dir,
        });

        if is_dir {
            let mut stack = vec![target.path.clone()];
            while let Some(dir) = stack.pop() {
                if cancel.load(Ordering::Relaxed) {
                    return Err("Operación cancelada.".into());
                }
                let entries = match fs::read_dir(&dir) {
                    Ok(rd) => rd,
                    Err(e) => {
                        let msg = format!("{} — {e}", dir.display());
                        snap.issues.push(msg.clone());
                        log(msg);
                        continue;
                    }
                };
                for entry in entries.flatten() {
                    let p = entry.path();
                    if util::is_legacy_junction(&p) {
                        continue;
                    }
                    if skip.is_some_and(|s| s == p) {
                        log(format!("{} — es la imagen del pendrive, no se copia.", p.display()));
                        continue;
                    }
                    if util::is_reparse_point(&p) {
                        let msg = format!("{} — enlace o archivo sincronizado omitido.", p.display());
                        snap.issues.push(msg.clone());
                        log(msg);
                        continue;
                    }
                    let Ok(rel_path) = p.strip_prefix(&target.path) else { continue };
                    let rel = rel_path.to_string_lossy().into_owned();
                    let folder = p.is_dir();
                    if !target.filter.matches(&rel, folder) {
                        continue;
                    }
                    match util::safe_child(&data_dir, &rel) {
                        Ok(dst) => {
                            if folder {
                                if let Err(e) = fs::create_dir_all(&dst) {
                                    let msg = format!("{rel} — {e}");
                                    snap.issues.push(msg.clone());
                                    log(msg);
                                } else {
                                    snap.folders.push(SavedFolder { target: target.id.clone(), relative: rel });
                                    stack.push(p);
                                }
                            } else {
                                match util::copy_verified(&p, &dst, None, None, cancel) {
                                    Ok(hash) => {
                                        let len = fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
                                        snap.files.push(SavedFile {
                                            target: target.id.clone(),
                                            relative: rel,
                                            length: len,
                                            sha256: hash,
                                        });
                                    }
                                    Err(e) => {
                                        let msg = format!("{} — {e}", p.display());
                                        snap.issues.push(msg.clone());
                                        log(msg);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            snap.issues.push(e.clone());
                            log(e);
                        }
                    }
                }
            }
        } else {
            let dst = data_dir.join("archivo");
            match util::copy_verified(&target.path, &dst, None, None, cancel) {
                Ok(hash) => {
                    let len = fs::metadata(&dst).map(|m| m.len()).unwrap_or(0);
                    snap.files.push(SavedFile {
                        target: target.id.clone(),
                        relative: "archivo".into(),
                        length: len,
                        sha256: hash,
                    });
                }
                Err(e) => {
                    let msg = format!("{} — {e}", target.path.display());
                    snap.issues.push(msg.clone());
                    log(msg);
                }
            }
        }
    }

    let issues_count = snap.issues.len();
    let files_count = snap.files.len();
    util::write_json_atomic(&root.join(MANIFEST), &snap)?;
    log(format!(
        "Respaldo guardado · {files_count} archivos · {issues_count} incidencias."
    ));
    Ok((root, issues_count))
}

/// Busca el respaldo más nuevo dentro de una carpeta o un disco, hasta cuatro niveles.
pub fn find_manifest(dir: &Path) -> Option<PathBuf> {
    let mut level = vec![dir.to_path_buf()];
    let mut found: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for _ in 0..5 {
        let mut next = Vec::new();
        for d in level {
            let manifest = d.join(MANIFEST);
            if let Ok(meta) = fs::metadata(&manifest) {
                found.push((meta.modified().unwrap_or(std::time::UNIX_EPOCH), manifest));
                continue;
            }
            // file_type no sigue enlaces, así que no hay vueltas infinitas.
            next.extend(fs::read_dir(&d).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()));
            if next.len() > 20_000 { break; }
        }
        level = next;
    }
    found.into_iter().max().map(|(_, p)| p)
}

pub fn load_snapshot(manifest_path: &Path) -> Result<LoadedSnapshot, String> {
    let nested;
    let manifest_path = if manifest_path.is_dir() {
        nested = find_manifest(manifest_path).ok_or("No hay ningún respaldo de LapiFormateo en esa carpeta.")?;
        nested.as_path()
    } else {
        manifest_path
    };
    let raw = fs::read_to_string(manifest_path).map_err(|e| e.to_string())?;
    let snapshot: Snapshot =
        serde_json::from_str(&raw).map_err(|e| format!("Manifiesto inválido: {e}"))?;
    if snapshot.version != 1 {
        return Err("Versión de respaldo no compatible.".into());
    }
    let root = manifest_path
        .parent()
        .ok_or("Ruta de manifiesto inválida.")?
        .to_path_buf();

    let current_catalog = catalog(&[]);
    let by_id: HashMap<String, PathBuf> = current_catalog
        .into_iter()
        .map(|t| (t.id.to_ascii_lowercase(), t.path))
        .collect();

    let mut destinations = HashMap::new();
    for t in &snapshot.targets {
        if !t.custom {
            if let Some(p) = by_id.get(&t.id.to_ascii_lowercase()) {
                destinations.insert(t.id.clone(), p.to_string_lossy().into_owned());
            }
        }
    }
    let mut file_counts = HashMap::new();
    for f in &snapshot.files {
        *file_counts.entry(f.target.clone()).or_insert(0) += 1;
    }

    Ok(LoadedSnapshot {
        root,
        snapshot,
        destinations,
        file_counts,
    })
}

pub fn verify_snapshot(
    loaded: &LoadedSnapshot,
    selected_ids: Option<&HashSet<String>>,
    log: &dyn Fn(String),
    cancel: &AtomicBool,
) -> Result<usize, String> {
    let mut ok = 0usize;
    let mut errors = 0usize;
    for f in &loaded.snapshot.files {
        if let Some(sel) = selected_ids {
            if !sel.contains(&f.target) {
                continue;
            }
        }
        if cancel.load(Ordering::Relaxed) {
            return Err("Operación cancelada.".into());
        }
        let path = loaded.root.join("datos").join(&f.target).join(&f.relative);
        let len = fs::metadata(&path).map(|m| m.len()).unwrap_or(u64::MAX);
        if len != f.length {
            errors += 1;
            log(format!("{} — tamaño incorrecto o archivo faltante.", f.relative));
            continue;
        }
        match util::sha256_file(&path, cancel) {
            Ok(h) if h.eq_ignore_ascii_case(&f.sha256) => ok += 1,
            Ok(_) => {
                errors += 1;
                log(format!("{} — SHA-256 no coincide.", f.relative));
            }
            Err(e) => {
                errors += 1;
                log(format!("{} — {e}", f.relative));
            }
        }
    }
    log(format!(
        "Verificación · {ok} archivos correctos · {errors} errores de integridad."
    ));
    Ok(errors)
}

pub fn restore_snapshot(
    loaded: &LoadedSnapshot,
    selected_ids: &HashSet<String>,
    replace: bool,
    log: &dyn Fn(String),
    cancel: &AtomicBool,
) -> Result<usize, String> {
    if verify_snapshot(loaded, Some(selected_ids), log, cancel)? > 0 {
        return Err("La selección contiene archivos dañados o faltantes.".into());
    }
    let stamp = Utc::now().format("%Y%m%d-%H%M%S");
    let mut restored = 0usize;
    let mut identical = 0usize;
    let mut conflicts = 0usize;
    let mut errors = 0usize;

    for target in &loaded.snapshot.targets {
        if !selected_ids.contains(&target.id) {
            continue;
        }
        let Some(dst_str) = loaded.destinations.get(&target.id) else {
            return Err(format!("Elegí un destino para {}.", target.label));
        };
        let dst_root = PathBuf::from(dst_str);
        log(format!("Restaurando {} → {}", target.label, dst_root.display()));
        if target.directory {
            let _ = fs::create_dir_all(&dst_root);
        }
        for file in loaded.snapshot.files.iter().filter(|f| f.target == target.id) {
            if cancel.load(Ordering::Relaxed) {
                return Err("Operación cancelada.".into());
            }
            let src = loaded.root.join("datos").join(&target.id).join(&file.relative);
            let to = if target.directory {
                match util::safe_child(&dst_root, &file.relative) {
                    Ok(p) => p,
                    Err(e) => {
                        errors += 1;
                        log(e);
                        continue;
                    }
                }
            } else {
                dst_root.clone()
            };
            let mut bak_path: Option<PathBuf> = None;
            if to.exists() {
                if let Ok(cur_hash) = util::sha256_file(&to, cancel) {
                    if cur_hash.eq_ignore_ascii_case(&file.sha256) {
                        identical += 1;
                        continue;
                    }
                }
                if !replace {
                    conflicts += 1;
                    log(format!("Conservado por conflicto: {}", to.display()));
                    continue;
                }
                let mut bak_os = to.as_os_str().to_os_string();
                bak_os.push(format!(".lapiformateo-{stamp}.bak"));
                bak_path = Some(PathBuf::from(bak_os));
            }
            match util::copy_verified(&src, &to, Some(&file.sha256), bak_path.as_deref(), cancel) {
                Ok(_) => restored += 1,
                Err(e) => {
                    errors += 1;
                    log(format!("{} — {e}", file.relative));
                }
            }
        }
    }
    log(format!(
        "Restauración · {restored} copiados · {identical} idénticos · {conflicts} conflictos · {errors} errores."
    ));
    Ok(errors + conflicts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_verify_and_restore_roundtrip() {
        let base = std::env::temp_dir().join(format!("lapiformateo-test-{}", Uuid::new_v4().simple()));
        let src_dir = base.join("source_app");
        let backup_dir = base.join("backups");
        let restore_dir = base.join("restored_app");
        fs::create_dir_all(src_dir.join("sub")).unwrap();
        fs::write(src_dir.join("config.json"), b"{\"theme\":\"dark\"}").unwrap();
        fs::write(src_dir.join("sub").join("notes.txt"), b"hola lapiformateo").unwrap();
        let skipped = src_dir.join("windows.iso");
        fs::write(&skipped, b"iso").unwrap();
        // Como los enlaces ocultos que Windows deja en Documentos.
        let (link, dest) = (src_dir.join("Mi musica"), base.join("otra"));
        fs::create_dir_all(&dest).unwrap();
        util::run_cmd("cmd.exe", &["/c", "mklink", "/J", &link.to_string_lossy(), &dest.to_string_lossy()], None).unwrap().require().unwrap();
        util::run_cmd("attrib.exe", &["+s", "+h", &link.to_string_lossy(), "/L"], None).unwrap().require().unwrap();

        let target = BackupTarget {
            id: "test-app".into(),
            group: "Pruebas".into(),
            label: "App de Prueba".into(),
            path: src_dir.clone(),
            filter: FilterKind::All,
            custom: true,
            present: true,
            running: vec![],
            drive: discovery::drive_root_of(&src_dir),
            on_system_drive: true,
        };

        let cancel = AtomicBool::new(false);
        let log = |_m: String| {};
        let (snap_root, issues) = create_backup(&backup_dir, &[target], Some(&skipped), &log, &cancel).unwrap();
        assert_eq!(issues, 0);

        let manifest = snap_root.join(MANIFEST);
        assert_eq!(find_manifest(snap_root.parent().unwrap()), Some(manifest.clone()), "alcanza con elegir la carpeta de arriba");
        assert!(manifest.exists());

        let mut loaded = load_snapshot(&manifest).unwrap();
        assert_eq!(loaded.snapshot.files.len(), 2);

        let verify_issues = verify_snapshot(&loaded, None, &log, &cancel).unwrap();
        assert_eq!(verify_issues, 0);

        loaded.destinations.insert("test-app".to_string(), restore_dir.to_string_lossy().into_owned());
        let selected: HashSet<String> = ["test-app".to_string()].into_iter().collect();
        let restore_issues = restore_snapshot(&loaded, &selected, false, &log, &cancel).unwrap();
        assert_eq!(restore_issues, 0);
        assert_eq!(fs::read_to_string(restore_dir.join("config.json")).unwrap(), "{\"theme\":\"dark\"}");
        assert_eq!(fs::read_to_string(restore_dir.join("sub").join("notes.txt")).unwrap(), "hola lapiformateo");

        // Modify restored file and test replace=true creates .bak
        fs::write(restore_dir.join("config.json"), b"{\"theme\":\"light\"}").unwrap();
        let restore_issues2 = restore_snapshot(&loaded, &selected, true, &log, &cancel).unwrap();
        assert_eq!(restore_issues2, 0);
        assert_eq!(fs::read_to_string(restore_dir.join("config.json")).unwrap(), "{\"theme\":\"dark\"}");
        let has_bak = fs::read_dir(&restore_dir)
            .unwrap()
            .flatten()
            .any(|e| e.file_name().to_string_lossy().ends_with(".bak"));
        assert!(has_bak, "Debe crear archivo .bak al reemplazar");

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn catalog_contains_expanded_targets_and_drive_metadata() {
        let items = catalog(&[]);
        assert!(items.len() >= 90, "Catálogo esperado >= 90 rutas, actual: {}", items.len());
        assert!(items.iter().any(|i| i.id == "ssh-keys"));
        assert!(items.iter().any(|i| i.id == "git-config"));
        assert!(items.iter().any(|i| i.id == "steam-userdata"));
        assert!(items.iter().any(|i| i.id == "powertoys"));
        assert!(items.iter().any(|i| i.id == "desktop"));
        let present_count = items.iter().filter(|i| i.present).count();
        println!("CATALOG TOTAL: {} rutas · {} detectadas en este equipo", items.len(), present_count);
    }
}
