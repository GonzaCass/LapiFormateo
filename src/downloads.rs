use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use regex::Regex;
use winreg::enums::*;
use winreg::RegKey;

use crate::util;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PackageSource {
    WinGet,
    GitHub,
    Official,
    Store,
}

#[derive(Clone, Debug)]
pub struct AppPackage {
    pub name: &'static str,
    pub group: &'static str,
    pub source: PackageSource,
    pub id: &'static str,
    pub page: &'static str,
    pub asset_regex: Option<&'static str>,
    pub portable: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AppVersion {
    pub installed: Option<String>,
    pub latest: Option<String>,
}

pub fn winget_path() -> Option<PathBuf> {
    let p = util::local_appdata().join(r"Microsoft\WindowsApps\winget.exe");
    p.exists().then_some(p)
}

pub fn catalog() -> Vec<AppPackage> {
    vec![
        // Hardware y monitoreo
        AppPackage { name: "NVCleanstall", group: "Hardware", source: PackageSource::WinGet, id: "TechPowerUp.NVCleanstall", page: "https://www.techpowerup.com/nvcleanstall/", asset_regex: None, portable: false },
        AppPackage { name: "MSI Afterburner", group: "Hardware", source: PackageSource::WinGet, id: "Guru3D.Afterburner", page: "https://www.msi.com/Landing/afterburner/graphics-cards", asset_regex: None, portable: false },
        AppPackage { name: "RivaTuner Statistics Server (RTSS)", group: "Hardware", source: PackageSource::WinGet, id: "Guru3D.RTSS", page: "https://www.guru3d.com/download/rtss-rivatuner-statistics-server-download/", asset_regex: None, portable: false },
        AppPackage { name: "GPU Task Manager", group: "Hardware", source: PackageSource::GitHub, id: "shanselman/gputaskman", page: "https://github.com/shanselman/gputaskman/releases/latest", asset_regex: Some(r"^gputaskman-.+-windows-x64\.zip$"), portable: true },
        AppPackage { name: "HyperHDR", group: "Hardware", source: PackageSource::GitHub, id: "awawa-dev/HyperHDR", page: "https://github.com/awawa-dev/HyperHDR/releases/latest", asset_regex: Some(r"^HyperHDR-.+-Windows-(AMD64|x64)\.exe$"), portable: false },
        // Periféricos y RGB
        AppPackage { name: "HYTE Nexus", group: "Periféricos y RGB", source: PackageSource::Official, id: "hyte-nexus", page: "https://hyte.com/nexus/releases", asset_regex: None, portable: false },
        AppPackage { name: "Logitech G HUB", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Logitech.GHUB", page: "https://www.logitechg.com/es-ar/innovation/g-hub.html", asset_regex: None, portable: false },
        AppPackage { name: "Logi Options+", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Logitech.OptionsPlus", page: "https://www.logitech.com/es-ar/software/logi-options-plus.html", asset_regex: None, portable: false },
        AppPackage { name: "Corsair iCUE 5", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Corsair.iCUE.5", page: "https://www.corsair.com/us/en/s/icue", asset_regex: None, portable: false },
        AppPackage { name: "SteelSeries GG (Sonar)", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "SteelSeries.GG", page: "https://steelseries.com/gg", asset_regex: None, portable: false },
        AppPackage { name: "Elgato Stream Deck", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Elgato.StreamDeck", page: "https://www.elgato.com/downloads", asset_regex: None, portable: false },
        AppPackage { name: "OpenRGB", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "OpenRGB.OpenRGB", page: "https://openrgb.org/", asset_regex: None, portable: false },
        // Juegos y ritmo
        AppPackage { name: "Steam", group: "Juegos", source: PackageSource::WinGet, id: "Valve.Steam", page: "https://store.steampowered.com/about/", asset_regex: None, portable: false },
        AppPackage { name: "Epic Games Launcher", group: "Juegos", source: PackageSource::WinGet, id: "EpicGames.EpicGamesLauncher", page: "https://store.epicgames.com/download", asset_regex: None, portable: false },
        AppPackage { name: "League of Legends (LAS)", group: "Juegos", source: PackageSource::WinGet, id: "RiotGames.LeagueOfLegends.LA2", page: "https://www.leagueoflegends.com/es-ar/download/", asset_regex: None, portable: false },
        AppPackage { name: "CurseForge", group: "Juegos", source: PackageSource::WinGet, id: "Overwolf.CurseForge", page: "https://www.curseforge.com/download/app", asset_regex: None, portable: false },
        AppPackage { name: "Clone Hero", group: "Juegos", source: PackageSource::WinGet, id: "CloneHeroTeam.CloneHero", page: "https://clonehero.net/", asset_regex: None, portable: false },
        AppPackage { name: "osu!", group: "Juegos", source: PackageSource::WinGet, id: "ppy.osu", page: "https://osu.ppy.sh/home/download", asset_regex: None, portable: false },
        // Navegadores
        AppPackage { name: "Google Chrome", group: "Navegadores", source: PackageSource::WinGet, id: "Google.Chrome", page: "https://www.google.com/chrome/", asset_regex: None, portable: false },
        AppPackage { name: "Brave", group: "Navegadores", source: PackageSource::WinGet, id: "Brave.Brave", page: "https://brave.com/download/", asset_regex: None, portable: false },
        AppPackage { name: "Vivaldi", group: "Navegadores", source: PackageSource::WinGet, id: "Vivaldi.Vivaldi", page: "https://vivaldi.com/download/", asset_regex: None, portable: false },
        AppPackage { name: "Mozilla Firefox", group: "Navegadores", source: PackageSource::WinGet, id: "Mozilla.Firefox", page: "https://www.mozilla.org/firefox/new/", asset_regex: None, portable: false },
        // IA
        AppPackage { name: "Claude Desktop", group: "IA", source: PackageSource::WinGet, id: "Anthropic.Claude", page: "https://claude.com/download", asset_regex: None, portable: false },
        AppPackage { name: "Codex CLI", group: "IA", source: PackageSource::WinGet, id: "OpenAI.Codex", page: "https://github.com/openai/codex/releases/latest", asset_regex: None, portable: false },
        AppPackage { name: "ChatGPT para Windows", group: "IA", source: PackageSource::WinGet, id: "OpenAI.ChatGPT", page: "https://chatgpt.com/download/", asset_regex: None, portable: false },
        AppPackage { name: "Google Antigravity", group: "IA", source: PackageSource::WinGet, id: "Google.Antigravity", page: "https://antigravity.google/download", asset_regex: None, portable: false },
        AppPackage { name: "LM Studio", group: "IA", source: PackageSource::WinGet, id: "ElementLabs.LMStudio", page: "https://lmstudio.ai/", asset_regex: None, portable: false },
        AppPackage { name: "Jan", group: "IA", source: PackageSource::WinGet, id: "Jan.Jan", page: "https://jan.ai/", asset_regex: None, portable: false },
        AppPackage { name: "GPT4All", group: "IA", source: PackageSource::WinGet, id: "nomic.gpt4all", page: "https://www.nomic.ai/gpt4all", asset_regex: None, portable: false },
        AppPackage { name: "Ollama", group: "IA", source: PackageSource::WinGet, id: "Ollama.Ollama", page: "https://ollama.com/download", asset_regex: None, portable: false },
        AppPackage { name: "Chatbox", group: "IA", source: PackageSource::WinGet, id: "Bin-Huang.Chatbox", page: "https://chatboxai.app/", asset_regex: None, portable: false },
        AppPackage { name: "Capy", group: "IA", source: PackageSource::Official, id: "capy", page: "https://capy.ai/download", asset_regex: None, portable: false },
        // Streaming y diseño
        AppPackage { name: "OBS Studio", group: "Streaming y diseño", source: PackageSource::WinGet, id: "OBSProject.OBSStudio", page: "https://obsproject.com/download", asset_regex: None, portable: false },
        AppPackage { name: "Streamlabs Desktop", group: "Streaming y diseño", source: PackageSource::WinGet, id: "Streamlabs.Streamlabs", page: "https://streamlabs.com/", asset_regex: None, portable: false },
        AppPackage { name: "Adobe Creative Cloud", group: "Streaming y diseño", source: PackageSource::WinGet, id: "Adobe.CreativeCloud", page: "https://creativecloud.adobe.com/apps/download/creative-cloud", asset_regex: None, portable: false },
        // Impresión 3D
        AppPackage { name: "Bambu Studio", group: "Impresión 3D", source: PackageSource::WinGet, id: "Bambulab.Bambustudio", page: "https://bambulab.com/en/download/studio", asset_regex: None, portable: false },
        AppPackage { name: "OrcaSlicer", group: "Impresión 3D", source: PackageSource::WinGet, id: "SoftFever.OrcaSlicer", page: "https://github.com/SoftFever/OrcaSlicer/releases/latest", asset_regex: None, portable: false },
        AppPackage { name: "UltiMaker Cura", group: "Impresión 3D", source: PackageSource::WinGet, id: "Ultimaker.Cura", page: "https://ultimaker.com/software/ultimaker-cura/", asset_regex: None, portable: false },
        AppPackage { name: "PrusaSlicer", group: "Impresión 3D", source: PackageSource::WinGet, id: "Prusa3D.PrusaSlicer", page: "https://www.prusa3d.com/page/prusaslicer_424/", asset_regex: None, portable: false },
        // Multimedia y música
        AppPackage { name: "VLC", group: "Multimedia", source: PackageSource::WinGet, id: "VideoLAN.VLC", page: "https://www.videolan.org/vlc/", asset_regex: None, portable: false },
        AppPackage { name: "Apple Music", group: "Multimedia", source: PackageSource::Store, id: "9PFHDD62MXS1", page: "https://apps.microsoft.com/detail/9PFHDD62MXS1", asset_regex: None, portable: false },
        AppPackage { name: "Spotifast", group: "Multimedia", source: PackageSource::GitHub, id: "crmne/spotifast", page: "https://spotifast.rocks/", asset_regex: Some(r"^spotifast-.+-x86_64-pc-windows-msvc\.msi$"), portable: false },
        AppPackage { name: "ytm-rs", group: "Multimedia", source: PackageSource::GitHub, id: "grapedjuice/ytm-rs", page: "https://github.com/grapedjuice/ytm-rs/releases/latest", asset_regex: Some(r"^ytm-rs-setup-[\d.]+(?:-x64)?\.exe$"), portable: false },
        AppPackage { name: "REAPER", group: "Música y audio", source: PackageSource::WinGet, id: "Cockos.REAPER", page: "https://www.reaper.fm/download.php", asset_regex: None, portable: false },
        AppPackage { name: "Audacity", group: "Música y audio", source: PackageSource::WinGet, id: "Audacity.Audacity", page: "https://www.audacityteam.org/download/", asset_regex: None, portable: false },
        AppPackage { name: "Voicemeeter", group: "Música y audio", source: PackageSource::WinGet, id: "VB-Audio.Voicemeeter", page: "https://vb-audio.com/Voicemeeter/", asset_regex: None, portable: false },
        AppPackage { name: "Elgato Wave Link", group: "Música y audio", source: PackageSource::WinGet, id: "Elgato.WaveLink", page: "https://www.elgato.com/downloads", asset_regex: None, portable: false },
        AppPackage { name: "FxSound", group: "Música y audio", source: PackageSource::WinGet, id: "FxSound.FxSound", page: "https://www.fxsound.com/download", asset_regex: None, portable: false },
        // Comunidad, edición, desarrollo, conexiones y herramientas
        AppPackage { name: "Discord", group: "Comunidad", source: PackageSource::WinGet, id: "Discord.Discord", page: "https://discord.com/download", asset_regex: None, portable: false },
        AppPackage { name: "Root", group: "Comunidad", source: PackageSource::Official, id: "root", page: "https://www.rootapp.com/download", asset_regex: None, portable: false },
        AppPackage { name: "Visual Studio Code", group: "Edición", source: PackageSource::WinGet, id: "Microsoft.VisualStudioCode", page: "https://code.visualstudio.com/download", asset_regex: None, portable: false },
        AppPackage { name: "Notepad++", group: "Edición", source: PackageSource::WinGet, id: "Notepad++.Notepad++", page: "https://notepad-plus-plus.org/downloads/", asset_regex: None, portable: false },
        AppPackage { name: "Obsidian", group: "Edición", source: PackageSource::WinGet, id: "Obsidian.Obsidian", page: "https://obsidian.md/download", asset_regex: None, portable: false },
        AppPackage { name: "DBeaver Community", group: "Desarrollo", source: PackageSource::WinGet, id: "DBeaver.DBeaver.Community", page: "https://dbeaver.io/download/", asset_regex: None, portable: false },
        AppPackage { name: "Bruno", group: "Desarrollo", source: PackageSource::WinGet, id: "Bruno.Bruno", page: "https://www.usebruno.com/downloads", asset_regex: None, portable: false },
        AppPackage { name: "Postman", group: "Desarrollo", source: PackageSource::WinGet, id: "Postman.Postman", page: "https://www.postman.com/downloads/", asset_regex: None, portable: false },
        AppPackage { name: "mRemoteNG", group: "Conexiones", source: PackageSource::WinGet, id: "mRemoteNG.mRemoteNG", page: "https://github.com/mRemoteNG/mRemoteNG/releases", asset_regex: None, portable: false },
        AppPackage { name: "MobaXterm", group: "Conexiones", source: PackageSource::WinGet, id: "Mobatek.MobaXterm", page: "https://mobaxterm.mobatek.net/download.html", asset_regex: None, portable: false },
        AppPackage { name: "WinSCP", group: "Conexiones", source: PackageSource::WinGet, id: "WinSCP.WinSCP", page: "https://winscp.net/eng/download.php", asset_regex: None, portable: false },
        AppPackage { name: "WireGuard", group: "Conexiones", source: PackageSource::WinGet, id: "WireGuard.WireGuard", page: "https://www.wireguard.com/install/", asset_regex: None, portable: false },
        AppPackage { name: "WinRAR", group: "Herramientas", source: PackageSource::WinGet, id: "RARLab.WinRAR", page: "https://www.rarlab.com/download.htm", asset_regex: None, portable: false },
        AppPackage { name: "JDownloader 2", group: "Herramientas", source: PackageSource::WinGet, id: "AppWork.JDownloader", page: "https://jdownloader.org/download/index", asset_regex: None, portable: false },
        AppPackage { name: "Deluge", group: "Herramientas", source: PackageSource::WinGet, id: "DelugeTeam.Deluge", page: "https://dev.deluge-torrent.org/wiki/Download", asset_regex: None, portable: false },
        AppPackage { name: "rustyfiles", group: "Herramientas", source: PackageSource::GitHub, id: "gelenmedya/rustyfiles", page: "https://www.rustyfiles.com/", asset_regex: Some(r"^rustyfiles-win-Setup\.exe$"), portable: false },
    ]
}

fn match_registry_name(id: &str, name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    match id {
        "Anthropic.Claude" => lower == "claude" || lower.contains("claude desktop"),
        "Microsoft.VisualStudioCode" => lower.contains("visual studio code"),
        "Guru3D.Afterburner" => lower.contains("msi afterburner"),
        "Guru3D.RTSS" => lower.contains("rivatuner statistics server"),
        "EpicGames.EpicGamesLauncher" => lower.contains("epic games launcher"),
        "RiotGames.LeagueOfLegends.LA2" => lower.contains("league of legends"),
        "ElementLabs.LMStudio" => lower.contains("lm studio"),
        "OBSProject.OBSStudio" => lower.contains("obs studio"),
        "Bambulab.Bambustudio" => lower.contains("bambu studio"),
        "Adobe.CreativeCloud" => lower.contains("adobe creative cloud"),
        "CloneHeroTeam.CloneHero" => lower.contains("clone hero"),
        "hyte-nexus" => lower.contains("hyte nexus"),
        "Logitech.GHUB" => lower.contains("logitech g hub"),
        "Logitech.OptionsPlus" => lower.contains("logi options+"),
        "Corsair.iCUE.5" => lower.contains("corsair icue"),
        "SteelSeries.GG" => lower.contains("steelseries gg"),
        "Elgato.StreamDeck" => lower.contains("elgato stream deck"),
        "Elgato.WaveLink" => lower.contains("elgato wave link"),
        "DBeaver.DBeaver.Community" => lower.contains("dbeaver"),
        "AppWork.JDownloader" => lower.contains("jdownloader"),
        "9PFHDD62MXS1" => lower.contains("apple music"),
        _ => {
            let tail = id.rsplit(['.', '/']).next().unwrap_or(id).to_ascii_lowercase();
            lower.starts_with(&tail)
        }
    }
}

pub fn detect_installed_versions() -> HashMap<String, AppVersion> {
    let mut reg_apps: Vec<(String, String)> = Vec::new();
    for (hive, flags) in [
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_64KEY),
        (HKEY_LOCAL_MACHINE, KEY_READ | KEY_WOW64_32KEY),
        (HKEY_CURRENT_USER, KEY_READ),
    ] {
        let root = RegKey::predef(hive);
        if let Ok(uninst) = root.open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            flags,
        ) {
            for key_name in uninst.enum_keys().flatten() {
                if let Ok(sub) = uninst.open_subkey_with_flags(&key_name, flags) {
                    if let Ok(name) = sub.get_value::<String, _>("DisplayName") {
                        let ver = sub
                            .get_value::<String, _>("DisplayVersion")
                            .unwrap_or_else(|_| "Instalado".into());
                        reg_apps.push((name, ver));
                    }
                }
            }
        }
    }

    let mut map: HashMap<String, AppVersion> = HashMap::new();
    for pkg in catalog() {
        let inst = reg_apps
            .iter()
            .find(|(n, _)| match_registry_name(pkg.id, n))
            .map(|(_, v)| v.clone());
        map.insert(
            pkg.id.into(),
            AppVersion {
                installed: inst,
                latest: None,
            },
        );
    }

    if let Some(wg) = winget_path() {
        if let Ok(out) = util::run_cmd(
            wg.to_str().unwrap_or("winget"),
            &["list", "--source", "winget", "--accept-source-agreements", "--disable-interactivity"],
            None,
        ) {
            if out.code == 0 {
                let split_re = Regex::new(r"\s{2,}").unwrap();
                for line in out.stdout.lines() {
                    let parts: Vec<&str> = split_re.split(line.trim()).collect();
                    if parts.len() >= 3 {
                        if let Some(entry) = map.get_mut(parts[1]) {
                            entry.installed = Some(parts[2].into());
                            if parts.len() >= 5 {
                                entry.latest = Some(parts[3].into());
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

pub fn http_client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent("LapiFormateo/2.0")
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| e.to_string())
}

pub fn download_file(url: &str, dest_dir: &Path, filename: &str, expected_sha: Option<&str>, log: &dyn Fn(String), cancel: &AtomicBool) -> Result<PathBuf, String> {
    fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let target = util::safe_child(dest_dir, filename)?;
    if let Some(sha) = expected_sha {
        if target.exists() {
            if let Ok(cur) = util::sha256_file(&target, cancel) {
                if cur.eq_ignore_ascii_case(sha) {
                    log(format!("Archivo existente verificado: {}", target.display()));
                    return Ok(target);
                }
            }
        }
    }
    let client = http_client()?;
    let mut resp = client.get(url).send().map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("HTTP {} al descargar {url}", resp.status()));
    }
    let tmp = target.with_extension("part");
    let mut out = File::create(&tmp).map_err(|e| e.to_string())?;
    resp.copy_to(&mut out).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    drop(out);

    if let Some(sha) = expected_sha {
        let got = util::sha256_file(&tmp, cancel)?;
        if !got.eq_ignore_ascii_case(sha) {
            let _ = fs::remove_file(&tmp);
            return Err("SHA-256 no coincide con el publicado.".into());
        }
    }
    fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
    log(format!("Descargado: {}", target.display()));
    Ok(target)
}

fn fetch_hyte_nexus_url() -> Result<(String, String), String> {
    let client = http_client()?;
    let html = client
        .get("https://hyte.com/nexus/releases")
        .send()
        .map_err(|e| e.to_string())?
        .text()
        .map_err(|e| e.to_string())?;
    let re = Regex::new(r"https://prod\.hyte\.com/HYTE(?:%20|\+)Nexus(?:%20|\+)Setup(?:%20|\+)([\d.]+)\.exe").unwrap();
    let caps = re
        .captures(&html)
        .ok_or("No se encontró el instalador oficial de HYTE Nexus.")?;
    Ok((caps[1].to_string(), caps[0].to_string()))
}

pub fn process_packages(
    selected: &[AppPackage],
    folder: Option<&Path>,
    install: bool,
    log: &dyn Fn(String),
    cancel: &AtomicBool,
) -> usize {
    let mut errors = 0;
    for pkg in selected {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            break;
        }
        log(format!("Procesando {}…", pkg.name));
        let res: Result<(), String> = (|| {
            match pkg.source {
                PackageSource::WinGet => {
                    let wg = winget_path().ok_or("Falta WinGet (App Installer).")?;
                    let wg_s = wg.to_string_lossy().into_owned();
                    let mut args = vec![
                        if install { "install" } else { "download" }.to_string(),
                        "--id".into(),
                        pkg.id.into(),
                        "--exact".into(),
                        "--source".into(),
                        "winget".into(),
                        "--accept-package-agreements".into(),
                        "--accept-source-agreements".into(),
                        "--disable-interactivity".into(),
                    ];
                    if !install {
                        let out_dir = util::safe_child(folder.unwrap(), pkg.id)?;
                        fs::create_dir_all(&out_dir).map_err(|e| e.to_string())?;
                        args.push("--download-directory".into());
                        args.push(out_dir.to_string_lossy().into_owned());
                    }
                    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
                    let out = util::run_cmd(&wg_s, &arg_refs, None)?;
                    if out.code == -1978335189i32 && install {
                        log(format!("{} · ya está instalada la última versión.", pkg.name));
                    } else {
                        log(out.require()?);
                    }
                }
                PackageSource::Store => {
                    if !install {
                        log(format!("{} · app de Microsoft Store, usá Instalar o el enlace Sitio.", pkg.name));
                        return Ok(());
                    }
                    let wg = winget_path().ok_or("Falta WinGet (App Installer).")?;
                    let out = util::run_cmd(
                        wg.to_str().unwrap_or("winget"),
                        &["install", "--id", pkg.id, "--exact", "--source", "msstore", "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"],
                        None,
                    )?;
                    if out.code == -1978335189i32 {
                        log(format!("{} · ya está instalada.", pkg.name));
                    } else {
                        log(out.require()?);
                    }
                }
                PackageSource::GitHub => {
                    let client = http_client()?;
                    let json: serde_json::Value = client
                        .get(format!("https://api.github.com/repos/{}/releases/latest", pkg.id))
                        .send()
                        .map_err(|e| e.to_string())?
                        .json()
                        .map_err(|e| e.to_string())?;
                    let re = Regex::new(pkg.asset_regex.unwrap()).map_err(|e| e.to_string())?;
                    let assets = json["assets"].as_array().ok_or("Sin archivos en release.")?;
                    let found = assets
                        .iter()
                        .find(|a| a["name"].as_str().is_some_and(|n| re.is_match(n)))
                        .ok_or("No se encontró el instalador de Windows en la publicación.")?;
                    let name = found["name"].as_str().unwrap();
                    let url = found["browser_download_url"].as_str().unwrap();
                    let sha = found["digest"].as_str().and_then(|d| d.strip_prefix("sha256:"));
                    let cache = folder.map(PathBuf::from).unwrap_or_else(|| util::state_dir().join("Instaladores"));
                    let saved = download_file(url, &cache.join(pkg.id.replace('/', "-")), name, sha, log, cancel)?;
                    if install {
                        if pkg.portable {
                            let port_dir = util::state_dir().join("Portables").join(pkg.id.replace('/', "-"));
                            fs::create_dir_all(&port_dir).map_err(|e| e.to_string())?;
                            let file = File::open(&saved).map_err(|e| e.to_string())?;
                            let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
                            archive.extract(&port_dir).map_err(|e| e.to_string())?;
                            log(format!("Portable extraído en {}", port_dir.display()));
                        } else {
                            util::open_shell(&saved.to_string_lossy())?;
                        }
                    }
                }
                PackageSource::Official => {
                    let cache = folder.map(PathBuf::from).unwrap_or_else(|| util::state_dir().join("Instaladores"));
                    let (filename, url) = match pkg.id {
                        "capy" => ("Capy-Setup.exe".to_string(), "https://capy.ai/download/windows".to_string()),
                        "root" => ("Root-win-Setup.exe".to_string(), "https://installer.rootapp.com/installer/Windows/X64/Root-win-Setup.exe".to_string()),
                        "hyte-nexus" => {
                            let (ver, u) = fetch_hyte_nexus_url()?;
                            (format!("HYTE-Nexus-Setup-{ver}.exe"), u)
                        }
                        _ => return Err("Origen oficial desconocido.".into()),
                    };
                    let saved = download_file(&url, &cache.join(pkg.id), &filename, None, log, cancel)?;
                    if install {
                        log(format!("Instalador oficial descargado: {}", saved.display()));
                        util::open_shell(&saved.to_string_lossy())?;
                    }
                }
            }
            Ok(())
        })();
        if let Err(e) = res {
            errors += 1;
            log(format!("{} — {e}", pkg.name));
        }
    }
    errors
}
