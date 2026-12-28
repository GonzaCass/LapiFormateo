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
    FormAI,
    /// Aplicación web: se agrega al menú Inicio y se abre en su propia ventana.
    Web,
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
    pub description: &'static str,
}

#[derive(Clone, Debug)]
struct FormAiArtifact {
    version: String,
    file: String,
    url: String,
    sha256: Option<String>,
    kind: String,
}

fn fetch_formai_catalog() -> Result<HashMap<String, FormAiArtifact>, String> {
    let client = http_client()?;
    let urls = [
        "https://dl.formai.tools/catalog/apps.json",
        "https://dl.formai.studio/catalog/apps.json",
    ];
    let mut last_err = String::from("No se pudo conectar al catálogo de FormAI.");
    let mut json_val: Option<serde_json::Value> = None;
    for url in urls {
        match client.get(url).send() {
            Ok(resp) if resp.status().is_success() => match resp.json::<serde_json::Value>() {
                Ok(v) => {
                    json_val = Some(v);
                    break;
                }
                Err(e) => last_err = e.to_string(),
            },
            Ok(resp) => last_err = format!("HTTP {} en {url}", resp.status()),
            Err(e) => last_err = e.to_string(),
        }
    }
    let root = json_val.ok_or(last_err)?;
    let products = root["products"]
        .as_array()
        .ok_or("Catálogo FormAI sin lista de productos.")?;
    let mut map = HashMap::new();
    for p in products {
        let Some(pid) = p["id"].as_str() else { continue };
        let ch = &p["channels"]["stable"];
        let Some(version) = ch["version"].as_str() else { continue };
        let Some(arts) = ch["artifacts"].as_array() else { continue };
        let win_arts: Vec<&serde_json::Value> = arts
            .iter()
            .filter(|a| a["platform"].as_str() == Some("windows") && a["arch"].as_str() == Some("x86_64"))
            .collect();
        let chosen = win_arts
            .iter()
            .find(|a| a["kind"].as_str() == Some("nsis"))
            .or_else(|| win_arts.iter().find(|a| a["kind"].as_str() == Some("msi")))
            .or_else(|| win_arts.iter().find(|a| a["kind"].as_str() == Some("zip")))
            .copied();
        if let Some(a) = chosen {
            if let (Some(file), Some(url)) = (a["file"].as_str(), a["url"].as_str()) {
                map.insert(
                    format!("formai:{pid}"),
                    FormAiArtifact {
                        version: version.to_string(),
                        file: file.to_string(),
                        url: url.to_string(),
                        sha256: a["sha256"].as_str().map(String::from),
                        kind: a["kind"].as_str().unwrap_or("nsis").to_string(),
                    },
                );
            }
        }
    }
    Ok(map)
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
    let mut list = vec![
        // LapiProgramas
        AppPackage { name: "LapiCleaner", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiCleaner", page: "https://github.com/GonzaCass/LapiCleaner/releases/latest", asset_regex: Some(r"^LapiCleaner-Setup-[\d.]+\.exe$"), portable: false, description: "Limpieza y mantenimiento: muestra qué va a borrar antes de limpiar." },
        AppPackage { name: "LapiDefender", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiDefender", page: "https://github.com/GonzaCass/LapiDefender/releases/latest", asset_regex: Some(r"^LapiDefender-Setup-[\d.]+\.exe$"), portable: false, description: "Análisis de malware con cuarentena y reparaciones reversibles." },
        AppPackage { name: "LapiFix", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiFix", page: "https://github.com/GonzaCass/LapiFix/releases/latest", asset_regex: Some(r"^LapiFix-Setup-[\d.]+\.exe$"), portable: false, description: "Diagnóstico y reparación de Windows." },
        AppPackage { name: "LapiFTP", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiFTP", page: "https://github.com/GonzaCass/LapiFTP/releases/latest", asset_regex: Some(r"^LapiFTP-Setup-[\d.]+\.exe$"), portable: false, description: "Archivos por FTP y SFTP con consolas, NAS y otros equipos." },
        AppPackage { name: "LapiPDF", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiPDF", page: "https://github.com/GonzaCass/LapiPDF/releases/latest", asset_regex: Some(r"^LapiPDF-Setup-[\d.]+\.exe$"), portable: false, description: "Lector y editor de PDF." },
        AppPackage { name: "LapiDrive", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiDrive", page: "https://github.com/GonzaCass/LapiDrive/releases/latest", asset_regex: Some(r"^LapiDrive-UI\.exe$"), portable: true, description: "OneDrive liviano: elegís qué archivos tener en la PC." },
        AppPackage { name: "LapiDesk", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiDesk", page: "https://github.com/GonzaCass/LapiDesk/releases/latest", asset_regex: Some(r"^lapidesk\.exe$"), portable: true, description: "Escritorio remoto cifrado." },
        AppPackage { name: "LapiVac", group: "LapiProgramas", source: PackageSource::GitHub, id: "GonzaCass/LapiVac", page: "https://github.com/GonzaCass/LapiVac/releases/latest", asset_regex: Some(r"^LapiVac\.exe$"), portable: true, description: "Control de aspiradoras robot desde la PC." },
        // Hardware y monitoreo
        AppPackage { name: "NVCleanstall", group: "Hardware", source: PackageSource::WinGet, id: "TechPowerUp.NVCleanstall", page: "https://www.techpowerup.com/nvcleanstall/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "MSI Afterburner", group: "Hardware", source: PackageSource::WinGet, id: "Guru3D.Afterburner", page: "https://www.msi.com/Landing/afterburner/graphics-cards", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "RivaTuner Statistics Server (RTSS)", group: "Hardware", source: PackageSource::WinGet, id: "Guru3D.RTSS", page: "https://www.guru3d.com/download/rtss-rivatuner-statistics-server-download/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "GPU Task Manager", group: "Hardware", source: PackageSource::GitHub, id: "shanselman/gputaskman", page: "https://github.com/shanselman/gputaskman/releases/latest", asset_regex: Some(r"^gputaskman-.+-windows-x64\.zip$"), portable: true, description: "" },
        AppPackage { name: "HyperHDR", group: "Hardware", source: PackageSource::GitHub, id: "awawa-dev/HyperHDR", page: "https://github.com/awawa-dev/HyperHDR/releases/latest", asset_regex: Some(r"^HyperHDR-.+-Windows-(AMD64|x64)\.exe$"), portable: false, description: "" },
        // Periféricos y RGB
        AppPackage { name: "HYTE Nexus", group: "Periféricos y RGB", source: PackageSource::Official, id: "hyte-nexus", page: "https://hyte.com/nexus/releases", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Logitech G HUB", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Logitech.GHUB", page: "https://www.logitechg.com/es-ar/innovation/g-hub.html", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Logi Options+", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Logitech.OptionsPlus", page: "https://www.logitech.com/es-ar/software/logi-options-plus.html", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Corsair iCUE 5", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Corsair.iCUE.5", page: "https://www.corsair.com/us/en/s/icue", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "SteelSeries GG (Sonar)", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "SteelSeries.GG", page: "https://steelseries.com/gg", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Elgato Stream Deck", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "Elgato.StreamDeck", page: "https://www.elgato.com/downloads", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "OpenRGB", group: "Periféricos y RGB", source: PackageSource::WinGet, id: "OpenRGB.OpenRGB", page: "https://openrgb.org/", asset_regex: None, portable: false, description: "" },
        // Juegos y ritmo
        AppPackage { name: "Steam", group: "Juegos", source: PackageSource::WinGet, id: "Valve.Steam", page: "https://store.steampowered.com/about/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Epic Games Launcher", group: "Juegos", source: PackageSource::WinGet, id: "EpicGames.EpicGamesLauncher", page: "https://store.epicgames.com/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "League of Legends (LAS)", group: "Juegos", source: PackageSource::WinGet, id: "RiotGames.LeagueOfLegends.LA2", page: "https://www.leagueoflegends.com/es-ar/download/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "CurseForge", group: "Juegos", source: PackageSource::WinGet, id: "Overwolf.CurseForge", page: "https://www.curseforge.com/download/app", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Clone Hero", group: "Juegos", source: PackageSource::WinGet, id: "CloneHeroTeam.CloneHero", page: "https://clonehero.net/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "osu!", group: "Juegos", source: PackageSource::WinGet, id: "ppy.osu", page: "https://osu.ppy.sh/home/download", asset_regex: None, portable: false, description: "" },
        // Navegadores
        AppPackage { name: "Google Chrome", group: "Navegadores", source: PackageSource::WinGet, id: "Google.Chrome", page: "https://www.google.com/chrome/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Brave", group: "Navegadores", source: PackageSource::WinGet, id: "Brave.Brave", page: "https://brave.com/download/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Vivaldi", group: "Navegadores", source: PackageSource::WinGet, id: "Vivaldi.Vivaldi", page: "https://vivaldi.com/download/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Mozilla Firefox", group: "Navegadores", source: PackageSource::WinGet, id: "Mozilla.Firefox", page: "https://www.mozilla.org/firefox/new/", asset_regex: None, portable: false, description: "" },
        // IA
        AppPackage { name: "Claude Desktop", group: "IA", source: PackageSource::WinGet, id: "Anthropic.Claude", page: "https://claude.com/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Codex CLI", group: "IA", source: PackageSource::WinGet, id: "OpenAI.Codex", page: "https://github.com/openai/codex/releases/latest", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "ChatGPT para Windows", group: "IA", source: PackageSource::WinGet, id: "OpenAI.ChatGPT", page: "https://chatgpt.com/download/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Google Antigravity", group: "IA", source: PackageSource::WinGet, id: "Google.Antigravity", page: "https://antigravity.google/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "LM Studio", group: "IA", source: PackageSource::WinGet, id: "ElementLabs.LMStudio", page: "https://lmstudio.ai/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Jan", group: "IA", source: PackageSource::WinGet, id: "Jan.Jan", page: "https://jan.ai/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "GPT4All", group: "IA", source: PackageSource::WinGet, id: "nomic.gpt4all", page: "https://www.nomic.ai/gpt4all", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Ollama", group: "IA", source: PackageSource::WinGet, id: "Ollama.Ollama", page: "https://ollama.com/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Chatbox", group: "IA", source: PackageSource::WinGet, id: "Bin-Huang.Chatbox", page: "https://chatboxai.app/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Capy", group: "IA", source: PackageSource::Official, id: "capy", page: "https://capy.ai/download", asset_regex: None, portable: false, description: "" },
        // Streaming y diseño
        AppPackage { name: "OBS Studio", group: "Streaming y diseño", source: PackageSource::WinGet, id: "OBSProject.OBSStudio", page: "https://obsproject.com/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Streamlabs Desktop", group: "Streaming y diseño", source: PackageSource::WinGet, id: "Streamlabs.Streamlabs", page: "https://streamlabs.com/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Adobe Creative Cloud", group: "Streaming y diseño", source: PackageSource::WinGet, id: "Adobe.CreativeCloud", page: "https://creativecloud.adobe.com/apps/download/creative-cloud", asset_regex: None, portable: false, description: "" },
        // Impresión 3D
        AppPackage { name: "Bambu Studio", group: "Impresión 3D", source: PackageSource::WinGet, id: "Bambulab.Bambustudio", page: "https://bambulab.com/en/download/studio", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "OrcaSlicer", group: "Impresión 3D", source: PackageSource::WinGet, id: "SoftFever.OrcaSlicer", page: "https://github.com/SoftFever/OrcaSlicer/releases/latest", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "UltiMaker Cura", group: "Impresión 3D", source: PackageSource::WinGet, id: "Ultimaker.Cura", page: "https://ultimaker.com/software/ultimaker-cura/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "PrusaSlicer", group: "Impresión 3D", source: PackageSource::WinGet, id: "Prusa3D.PrusaSlicer", page: "https://www.prusa3d.com/page/prusaslicer_424/", asset_regex: None, portable: false, description: "" },
        // Multimedia y música
        AppPackage { name: "VLC", group: "Multimedia", source: PackageSource::WinGet, id: "VideoLAN.VLC", page: "https://www.videolan.org/vlc/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Apple Music", group: "Multimedia", source: PackageSource::Store, id: "9PFHDD62MXS1", page: "https://apps.microsoft.com/detail/9PFHDD62MXS1", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Spotifast", group: "Multimedia", source: PackageSource::GitHub, id: "crmne/spotifast", page: "https://spotifast.rocks/", asset_regex: Some(r"^spotifast-.+-x86_64-pc-windows-msvc\.msi$"), portable: false, description: "" },
        AppPackage { name: "ytm-rs", group: "Multimedia", source: PackageSource::GitHub, id: "grapedjuice/ytm-rs", page: "https://github.com/grapedjuice/ytm-rs/releases/latest", asset_regex: Some(r"^ytm-rs-setup-[\d.]+(?:-x64)?\.exe$"), portable: false, description: "" },
        AppPackage { name: "REAPER", group: "Música y audio", source: PackageSource::WinGet, id: "Cockos.REAPER", page: "https://www.reaper.fm/download.php", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Audacity", group: "Música y audio", source: PackageSource::WinGet, id: "Audacity.Audacity", page: "https://www.audacityteam.org/download/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Voicemeeter", group: "Música y audio", source: PackageSource::WinGet, id: "VB-Audio.Voicemeeter", page: "https://vb-audio.com/Voicemeeter/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Elgato Wave Link", group: "Música y audio", source: PackageSource::WinGet, id: "Elgato.WaveLink", page: "https://www.elgato.com/downloads", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "FxSound", group: "Música y audio", source: PackageSource::WinGet, id: "FxSound.FxSound", page: "https://www.fxsound.com/download", asset_regex: None, portable: false, description: "" },
        // Comunidad, edición, desarrollo, conexiones y herramientas
        AppPackage { name: "Discord", group: "Comunidad", source: PackageSource::WinGet, id: "Discord.Discord", page: "https://discord.com/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Root", group: "Comunidad", source: PackageSource::Official, id: "root", page: "https://www.rootapp.com/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Visual Studio Code", group: "Edición", source: PackageSource::WinGet, id: "Microsoft.VisualStudioCode", page: "https://code.visualstudio.com/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Notepad++", group: "Edición", source: PackageSource::WinGet, id: "Notepad++.Notepad++", page: "https://notepad-plus-plus.org/downloads/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Obsidian", group: "Edición", source: PackageSource::WinGet, id: "Obsidian.Obsidian", page: "https://obsidian.md/download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "DBeaver Community", group: "Desarrollo", source: PackageSource::WinGet, id: "DBeaver.DBeaver.Community", page: "https://dbeaver.io/download/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Bruno", group: "Desarrollo", source: PackageSource::WinGet, id: "Bruno.Bruno", page: "https://www.usebruno.com/downloads", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Postman", group: "Desarrollo", source: PackageSource::WinGet, id: "Postman.Postman", page: "https://www.postman.com/downloads/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "mRemoteNG", group: "Conexiones", source: PackageSource::WinGet, id: "mRemoteNG.mRemoteNG", page: "https://github.com/mRemoteNG/mRemoteNG/releases", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "MobaXterm", group: "Conexiones", source: PackageSource::WinGet, id: "Mobatek.MobaXterm", page: "https://mobaxterm.mobatek.net/download.html", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "WinSCP", group: "Conexiones", source: PackageSource::WinGet, id: "WinSCP.WinSCP", page: "https://winscp.net/eng/download.php", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "WireGuard", group: "Conexiones", source: PackageSource::WinGet, id: "WireGuard.WireGuard", page: "https://www.wireguard.com/install/", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "WinRAR", group: "Herramientas", source: PackageSource::WinGet, id: "RARLab.WinRAR", page: "https://www.rarlab.com/download.htm", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "JDownloader 2", group: "Herramientas", source: PackageSource::WinGet, id: "AppWork.JDownloader", page: "https://jdownloader.org/download/index", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "Deluge", group: "Herramientas", source: PackageSource::WinGet, id: "DelugeTeam.Deluge", page: "https://dev.deluge-torrent.org/wiki/Download", asset_regex: None, portable: false, description: "" },
        AppPackage { name: "rustyfiles", group: "Herramientas", source: PackageSource::GitHub, id: "gelenmedya/rustyfiles", page: "https://www.rustyfiles.com/", asset_regex: Some(r"^rustyfiles-win-Setup\.exe$"), portable: false, description: "" },
    ];

    // FormAI Suite (47 aplicaciones locales open-source del catálogo oficial de FormPortal)
    let formai_apps: &[(&str, &str, &str, &str, bool)] = &[
        ("formai:formai", "FormPortal", "https://github.com/nodemode-dev/formportal", "Lanzador oficial para instalar y actualizar toda la suite FormAI.", false),
        ("formai:formvis", "FormVis", "https://github.com/nodemode-dev/formvis", "Editor de imágenes por capas, máscaras, selecciones y pintura.", false),
        ("formai:formpath", "FormPath", "https://github.com/nodemode-dev/formpath", "Ilustración vectorial: trazados, formas, tipografía y mesas de trabajo.", false),
        ("formai:formcut", "FormCut", "https://github.com/nodemode-dev/formcut", "Editor de video local: corte, color, subtítulos y exportación.", false),
        ("formai:formvfx", "FormVFX", "https://github.com/nodemode-dev/formvfx", "Motion graphics y efectos visuales en línea de tiempo por capas.", false),
        ("formai:formwav", "FormWav", "https://github.com/nodemode-dev/formwav", "Editor de audio: grabación, reparación, mezcla y exportación.", false),
        ("formai:formencoder", "FormEncoder", "https://github.com/nodemode-dev/formencoder", "Conversor y compresor de video/audio por lotes con presets.", false),
        ("formai:formrec", "FormREC", "https://github.com/nodemode-dev/formrec", "Grabador de pantalla, podcasts y transmisiones locales.", false),
        ("formai:formlit", "FormLit", "https://github.com/nodemode-dev/formlit", "Biblioteca fotográfica y revelado RAW local.", false),
        ("formai:formdam", "FormDAM", "https://github.com/nodemode-dev/formdam", "Gestor y biblioteca de fotos, videos y recursos creativos.", false),
        ("formai:formdesign", "FormDesign", "https://github.com/nodemode-dev/formdesign", "Maquetación editorial y edición/firma de PDF en una sola app.", false),
        ("formai:formpdf", "FormPDF", "https://github.com/nodemode-dev/formpdf", "Editor de PDF local: ver, comentar, rellenar, firmar y editar.", false),
        ("formai:formmark", "FormMark", "https://github.com/nodemode-dev/formmark", "Estudio de íconos y fuentes tipográficas (OpenType e icon fonts).", false),
        ("formai:formref", "FormRef", "https://github.com/nodemode-dev/formref", "Tableros visuales de referencia para imágenes e ideas.", false),
        ("formai:formmorpheus", "FormMorpheus", "https://github.com/nodemode-dev/formmorpheus", "Estudio de animación cuadro a cuadro y keyframes.", false),
        ("formai:formpromo", "FormPromo", "https://github.com/nodemode-dev/formpromo", "Creación de videos promocionales editables desde tus medios.", false),
        ("formai:formcad", "FormCAD", "https://github.com/nodemode-dev/formcad", "Estudio CAD 2D/3D paramétrico y superficies NURBS (OpenCascade).", false),
        ("formai:formsculpt", "FormSculpt", "https://github.com/nodemode-dev/formsculpt", "Esculpido y modelado 3D en motor Rust.", false),
        ("formai:formsurface", "FormSurface", "https://github.com/nodemode-dev/formsurface", "Pintura de texturas y materiales directamente sobre modelos 3D.", false),
        ("formai:formrig", "FormRig", "https://github.com/nodemode-dev/formrig", "Rigging de personajes 3D: esqueleto, skinning, rostro y retargeting.", false),
        ("formai:formshot", "FormShot", "https://github.com/nodemode-dev/formshot", "Renderizado 3D físicamente basado (PBR) para productos.", false),
        ("formai:formavatar", "FormAvatar", "https://github.com/nodemode-dev/formavatar", "Avatares 2.5D por capas: rigging, animación y voz local.", false),
        ("formai:formdepth", "FormDepth", "https://github.com/nodemode-dev/formdepth", "Mapas de profundidad, máscaras y 3D a partir de fotos y video.", false),
        ("formai:formfabric", "FormFabric", "https://github.com/nodemode-dev/formfabric", "Diseño de patrones de indumentaria y simulación de telas.", false),
        ("formai:formblocks", "FormBlocks", "https://github.com/nodemode-dev/formblocks", "Construcción 3D con bloques sobre la librería abierta LDraw.", false),
        ("formai:formtxt", "FormTxt", "https://github.com/nodemode-dev/formtxt", "Procesador de textos local compatible con .docx y .odt.", false),
        ("formai:formcel", "FormCel", "https://github.com/nodemode-dev/formcel", "Hojas de cálculo locales compatibles con archivos de Excel.", false),
        ("formai:formslide", "FormDeck", "https://github.com/nodemode-dev/formslide", "Presentaciones y diapositivas locales con exportación.", false),
        ("formai:formmd", "Form.md", "https://github.com/nodemode-dev/formmd", "Documentos y bases de datos locales en un solo archivo SQLite.", false),
        ("formai:formcite", "FormCite", "https://github.com/nodemode-dev/formcite", "Gestor bibliográfico y formateo de citas CSL.", false),
        ("formai:formledger", "FormLedger", "https://github.com/nodemode-dev/formledger", "Contabilidad local: ventas, compras, pagos y stock.", false),
        ("formai:formlingo", "FormLingo", "https://github.com/nodemode-dev/formlingo", "Aprendizaje de idiomas y traductor offline sin cuenta.", false),
        ("formai:formweb", "FormWeb", "https://github.com/nodemode-dev/formweb", "Diseño visual y publicación de sitios web.", false),
        ("formai:formpublisher", "FormPublisher", "https://github.com/nodemode-dev/formpublisher", "Empaquetador y verificador de sitios FormWeb para hosting.", false),
        ("formai:formsocial", "FormSocial", "https://github.com/nodemode-dev/formsocial", "Redacción y publicación local de contenido para redes sociales.", false),
        ("formai:format", "FormAT", "https://github.com/nodemode-dev/format", "Espacio de chat y agentes con terminal, artefactos y documentos.", false),
        ("formai:formcraft", "FormCraft", "https://github.com/nodemode-dev/formcraft", "Estudio de generación IA (imágenes, video, audio y 3D) con tus API keys.", false),
        ("formai:formsubstrate", "FormSubstrate", "https://github.com/nodemode-dev/formsubstrate", "Editor de código con agentes Claude Code en git worktrees.", false),
        ("formai:formslot", "FormSlot", "https://github.com/nodemode-dev/formslot", "Memoria de repositorio para agentes de programación (portable).", true),
        ("formai:formmcp", "FormMCP", "https://github.com/nodemode-dev/formmcp", "Puente MCP unificado para conectar agentes con todas las apps FormAI.", false),
        ("formai:formskills", "FormSkills", "https://github.com/nodemode-dev/formskills", "Gestor de skills oficiales de la suite FormAI.", false),
        ("formai:formanything", "FormAnything", "https://github.com/nodemode-dev/formanything", "Estudio para crear, validar y compilar nuevas apps Form.", false),
        ("formai:formext", "form.ext", "https://github.com/nodemode-dev/formext", "Estudio para desarrollar y empaquetar extensiones de FormAI.", false),
        ("formai:formnet", "FormNET", "https://github.com/nodemode-dev/formnet", "Inspector de red para todo el equipo: qué envían webs y apps.", false),
        ("formai:formtools", "FormTools", "https://github.com/nodemode-dev/formtools", "Visor universal de archivos, herramientas de imagen por lotes y visor 3D.", false),
        ("formai:formtray", "FormTray", "https://github.com/nodemode-dev/formtray", "Ícono unificado en la bandeja para lanzar y organizar apps FormAI.", false),
        ("formai:formchem", "FormChem", "https://github.com/nodemode-dev/formchem", "Dibujo de estructuras químicas, moléculas y reacciones.", false),
    ];

    for &(id, name, page, desc, portable) in formai_apps {
        list.push(AppPackage {
            name,
            group: "FormAI Suite",
            source: PackageSource::FormAI,
            id,
            page,
            asset_regex: None,
            portable,
            description: desc,
        });
    }

    // Everything, de Puter (github.com/HeyPuter/everything, MIT): solo las que tienen sitio publicado.
    let web_apps: &[(&str, &str, &str, &str)] = &[
        ("web:spreadsheet", "Spreadsheet", "https://spreadsheet.puter.com/", "Planillas de cálculo, como Excel o Google Sheets."),
        ("web:documents", "Documents", "https://documents.puter.com/", "Procesador de textos, como Word o Google Docs."),
        ("web:presentation", "Presentation", "https://presentation.puter.com/", "Presentaciones, como PowerPoint o Google Slides."),
        ("web:whiteboard", "Whiteboard", "https://whiteboard.puter.com/", "Pizarra para dibujar ideas en grupo, como Miro."),
        ("web:pdf", "PDF", "https://pdf.puter.com/", "Lector y editor de PDF, como Adobe Acrobat."),
        ("web:notes", "Notes", "https://notes.puter.com/", "Notas organizadas, como OneNote o Evernote."),
        ("web:records", "Records", "https://records.puter.com/", "Bases de datos en tablas, como Airtable o Access."),
        ("web:builder", "AI Site Builder", "https://builder.puter.com/", "Crea sitios web con IA, como Lovable o v0."),
        ("web:meetings", "Meetings", "https://meetings.puter.com/", "Videollamadas, como Zoom o Google Meet."),
        ("web:teamchat", "Teamchat", "https://teamchat.puter.com/", "Chat para equipos, como Slack."),
        ("web:email", "Email", "https://email.puter.com/", "Correo electrónico, como Gmail u Outlook."),
        ("web:contacts", "Contacts", "https://contacts.puter.com/", "Agenda de contactos, como Google Contacts."),
        ("web:calendar", "Calendar", "https://calendar.puter.com/", "Calendario, como Google Calendar."),
        ("web:signatures", "Signatures", "https://sign.puter.com/", "Firma de documentos, como DocuSign."),
        ("web:photo-studio", "Photo Studio", "https://ps.puter.com/", "Editor de imágenes, como Photoshop."),
        ("web:video-studio", "Video Studio", "https://vs.puter.com/", "Editor de video, como CapCut o Premiere."),
        ("web:vector-studio", "Vector Studio", "https://ves.puter.com/", "Ilustración vectorial, como Illustrator."),
        ("web:audio-studio", "Audio Studio", "https://as.puter.com/", "Editor de audio, como Adobe Audition."),
        ("web:music-studio", "Music Studio", "https://ms.puter.com/", "Producción musical, como FL Studio o Ableton Live."),
        ("web:3d", "3D Studio", "https://3d.puter.com/", "Modelado y animación 3D, como Maya o SketchUp."),
        ("web:cad", "CAD", "https://cad.puter.com/", "Planos técnicos en 2D, como AutoCAD."),
        ("web:parametric", "Parametric", "https://parametric.puter.com/", "Diseño de piezas 3D, como SolidWorks o Fusion."),
        ("web:circuits", "Circuits", "https://circuits.puter.com/", "Diseño de circuitos electrónicos, como Altium o Eagle."),
        ("web:building-design", "Building Design", "https://bd.puter.com/", "Diseño de edificios, como Revit o ArchiCAD."),
        ("web:tasks", "Tasks", "https://tasks.puter.com/", "Lista de tareas, como Todoist."),
        ("web:projects", "Projects", "https://projects.puter.com/", "Proyectos en tableros, como Trello o Asana."),
        ("web:wiki", "Wiki", "https://wiki.puter.com/", "Páginas y documentación en equipo, como Notion."),
        ("web:time-tracking", "Time Tracking", "https://tt.puter.com/", "Registro de horas, como Toggl o Clockify."),
        ("web:survey", "Surveys", "https://survey.puter.com/", "Encuestas y formularios, como Google Forms."),
        ("web:accounting", "Accounting", "https://accounting.puter.com/", "Contabilidad, como QuickBooks o Xero."),
        ("web:invoicing", "Invoicing", "https://invoicing.puter.com/", "Facturación y presupuestos, como Zoho Invoice."),
        ("web:cap-table", "Cap Table", "https://captable.puter.com/", "Participación de socios en una empresa, como Carta."),
        ("web:crm", "CRM", "https://crm.puter.com/", "Clientes y ventas, como HubSpot o Salesforce."),
        ("web:help-desk", "Help Desk", "https://help.puter.com/", "Atención al cliente con tickets, como Zendesk."),
        ("web:contracts", "Contracts", "https://contracts.puter.com/", "Gestión de contratos, como Juro."),
        ("web:pos", "Point of Sale", "https://pos.puter.com/", "Punto de venta para comercios, como Square."),
        ("web:inventory", "Inventory", "https://inventory.puter.com/", "Control de stock, como Zoho Inventory."),
        ("web:hiring", "Hiring", "https://hiring.puter.com/", "Selección de personal, como Greenhouse."),
        ("web:shifts", "Shifts", "https://shifts.puter.com/", "Turnos de trabajo, como Deputy."),
        ("web:childcare", "Childcare", "https://childcare.puter.com/", "Gestión de guarderías y jardines, como brightwheel."),
        ("web:legal", "Legal", "https://legal.puter.com/", "Gestión de estudios jurídicos, como Clio."),
        ("web:fleet", "Fleet", "https://fleet.puter.com/", "Mantenimiento de vehículos, como Fleetio."),
        ("web:api-client", "API Client", "https://apic.puter.com/", "Pruebas de API, como Postman o Insomnia."),
        ("web:chess", "Chess", "https://chess.puter.com/", "Ajedrez contra la PC, con otra persona o en línea."),
        ("web:backgammon", "Backgammon", "https://backgammon.puter.com/", "Backgammon contra la PC o con otra persona."),
        ("web:checkers", "Checkers", "https://checkers.puter.com/", "Damas contra la PC o con otra persona."),
        ("web:solitaire", "Solitaire", "https://solitaire.puter.com/", "Solitarios Klondike y Spider."),
        ("web:sudoku", "Sudoku", "https://sudoku.puter.com/", "Sudoku con cuatro niveles y pistas explicadas."),
    ];
    for &(id, name, page, desc) in web_apps {
        list.push(AppPackage { name, group: "Apps web (Everything)", source: PackageSource::Web, id, page, asset_regex: None, portable: false, description: desc });
    }

    list
}

fn start_menu() -> PathBuf {
    util::roaming().join(r"Microsoft\Windows\Start Menu\Programs")
}

/// Acceso directo del menú Inicio para lo que no trae instalador propio.
fn shortcut_path(menu: &Path, pkg: &AppPackage) -> Option<PathBuf> {
    let folder = match pkg.source {
        PackageSource::Web => "Everything",
        PackageSource::GitHub if pkg.group == "LapiProgramas" && pkg.portable => "LapiProgramas",
        _ => return None,
    };
    Some(menu.join(folder).join(format!("{}.lnk", pkg.name)))
}

fn create_shortcut(link: &Path, target: &Path, args: &str, icon: Option<&Path>, about: &str) -> Result<(), String> {
    fs::create_dir_all(link.parent().ok_or("Ruta inválida.")?).map_err(|e| e.to_string())?;
    let vars: HashMap<String, String> = [
        ("LF_LINK", link.to_string_lossy().into_owned()),
        ("LF_TARGET", target.to_string_lossy().into_owned()),
        ("LF_ARGS", args.to_string()),
        ("LF_ICON", icon.unwrap_or(target).to_string_lossy().into_owned()),
        ("LF_ABOUT", about.to_string()),
    ].into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    util::run_powershell(
        "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:LF_LINK); $s.TargetPath=$env:LF_TARGET; $s.Arguments=$env:LF_ARGS; $s.IconLocation=$env:LF_ICON+',0'; $s.Description=$env:LF_ABOUT; $s.Save()",
        Some(&vars),
    )?.require().map(|_| ())
}

/// Un navegador que sepa abrir un sitio en una ventana propia. Edge viene con Windows, pero se puede haber quitado.
fn app_browser() -> Option<PathBuf> {
    ["msedge.exe", "chrome.exe", "brave.exe", "vivaldi.exe"].iter().find_map(|exe| {
        [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE].iter().find_map(|&hive| {
            let key = RegKey::predef(hive).open_subkey(format!(r"Software\Microsoft\Windows\CurrentVersion\App Paths\{exe}")).ok()?;
            let path = PathBuf::from(key.get_value::<String, _>("").ok()?.trim_matches('"'));
            path.is_file().then_some(path)
        })
    })
}

fn add_web_app(pkg: &AppPackage, menu: &Path, icons: &Path) -> Result<PathBuf, String> {
    let browser = app_browser().ok_or("Hace falta Edge, Chrome, Brave o Vivaldi para abrirla en su propia ventana.")?;
    let link = shortcut_path(menu, pkg).ok_or("No es una app web.")?;
    let art = pkg.id.replace(':', "-");
    let ico = icons.join(format!("{art}.ico"));
    fs::create_dir_all(icons).map_err(|e| e.to_string())?;
    let png = crate::ui_icon(&art).ok_or("Falta el ícono de la app.")?;
    image::load_from_memory(&png).map_err(|e| e.to_string())?.save_with_format(&ico, image::ImageFormat::Ico).map_err(|e| e.to_string())?;
    create_shortcut(&link, &browser, &format!("--app={}", pkg.page), Some(&ico), pkg.description)?;
    Ok(link)
}

fn match_registry_name(pkg: &AppPackage, name: &str) -> bool {
    if pkg.source == PackageSource::Web { return false; }
    let lower = name.to_ascii_lowercase();
    if pkg.source == PackageSource::FormAI {
        let target = pkg.name.to_ascii_lowercase();
        return lower == target || lower.starts_with(&format!("{target} "));
    }
    match pkg.id {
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
            let tail = pkg.id.rsplit(['.', '/']).next().unwrap_or(pkg.id).to_ascii_lowercase();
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

    let formai_live = fetch_formai_catalog().unwrap_or_default();
    let mut map: HashMap<String, AppVersion> = HashMap::new();
    for pkg in catalog() {
        let inst = reg_apps
            .iter()
            .find(|(n, _)| match_registry_name(&pkg, n))
            .map(|(_, v)| v.clone())
            .or_else(|| shortcut_path(&start_menu(), &pkg).filter(|l| l.exists()).map(|_| "Instalado".into()));
        let latest = formai_live.get(pkg.id).map(|a| a.version.clone());
        map.insert(
            pkg.id.into(),
            AppVersion {
                installed: inst,
                latest,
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
    let mut formai_cache: Option<HashMap<String, FormAiArtifact>> = None;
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
                            if let Some(link) = shortcut_path(&start_menu(), pkg) {
                                let exe = util::safe_child(&port_dir, name)?;
                                fs::copy(&saved, &exe).map_err(|e| format!("No se pudo copiar. Si {} está abierto, cerralo y probá de nuevo ({e}).", pkg.name))?;
                                create_shortcut(&link, &exe, "", None, pkg.description)?;
                                log(format!("{} quedó en el menú Inicio, carpeta LapiProgramas.", pkg.name));
                                return Ok(());
                            }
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
                PackageSource::Web => {
                    if !install {
                        log(format!("{} · es una app web, no tiene instalador para descargar.", pkg.name));
                        return Ok(());
                    }
                    add_web_app(pkg, &start_menu(), &util::state_dir().join("Iconos"))?;
                    log(format!("{} quedó en el menú Inicio, carpeta Everything. Para quitarla, borrá ese acceso directo.", pkg.name));
                }
                PackageSource::FormAI => {
                    if formai_cache.is_none() {
                        log("Consultando catálogo oficial de FormAI (SHA-256)…".into());
                        formai_cache = Some(fetch_formai_catalog()?);
                    }
                    let art = formai_cache
                        .as_ref()
                        .and_then(|m| m.get(pkg.id))
                        .ok_or("No se encontró el instalador Windows x64 en el catálogo FormAI.")?;
                    let cache = folder.map(PathBuf::from).unwrap_or_else(|| util::state_dir().join("Instaladores"));
                    let sub = pkg.id.replace(':', "-");
                    let saved = download_file(&art.url, &cache.join(&sub), &art.file, art.sha256.as_deref(), log, cancel)?;
                    if install {
                        if art.kind == "zip" || pkg.portable {
                            let port_dir = util::state_dir().join("Portables").join(&sub);
                            fs::create_dir_all(&port_dir).map_err(|e| e.to_string())?;
                            let file = File::open(&saved).map_err(|e| e.to_string())?;
                            let mut archive = zip::ZipArchive::new(file).map_err(|e| e.to_string())?;
                            archive.extract(&port_dir).map_err(|e| e.to_string())?;
                            log(format!("{} v{} extraído en {}", pkg.name, art.version, port_dir.display()));
                        } else {
                            log(format!("Ejecutando instalador verificado (SHA-256) de {} v{}…", pkg.name, art.version));
                            util::open_shell(&saved.to_string_lossy())?;
                        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn app_catalog_has_unique_ids_and_valid_urls() {
        let items = catalog();
        assert!(items.len() >= 110, "Esperados >= 110 programas, actual: {}", items.len());
        let mut seen = HashSet::new();
        for item in &items {
            assert!(seen.insert(item.id), "ID duplicado en catálogo: {}", item.id);
            assert!(item.page.starts_with("https://"), "URL inválida en {}: {}", item.id, item.page);
            if let Some(pat) = item.asset_regex {
                Regex::new(pat).expect("Regex inválido en catálogo");
            }
        }
        let formai_count = items.iter().filter(|i| i.source == PackageSource::FormAI).count();
        assert_eq!(formai_count, 47);
        assert_eq!(items.iter().filter(|i| i.source == PackageSource::Web).count(), 48);
        for i in items.iter().filter(|i| i.source == PackageSource::Web) {
            assert!(crate::ui_icon(&i.id.replace(':', "-")).is_some(), "Falta el ícono de {}", i.id);
            assert!(!match_registry_name(i, i.name), "Una app web no se busca entre los programas instalados");
        }
        for i in items.iter().filter(|i| i.group == "LapiProgramas") {
            assert!(crate::ui_icon(&i.name.to_ascii_lowercase()).is_some(), "Falta el ícono de {}", i.name);
        }
    }

    /// Crea el acceso directo en una carpeta temporal, nunca en el menú Inicio real.
    #[test]
    fn web_app_shortcut() {
        let dir = std::env::temp_dir().join(format!("lapiformateo-web-{}", std::process::id()));
        let pkg = catalog().into_iter().find(|a| a.id == "web:photo-studio").unwrap();
        let link = add_web_app(&pkg, &dir.join("Menú"), &dir.join("Iconos")).unwrap();
        assert_eq!(link, dir.join("Menú").join("Everything").join("Photo Studio.lnk"));
        let vars = HashMap::from([("LF_LINK".to_string(), link.to_string_lossy().into_owned())]);
        let read = util::run_powershell("$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:LF_LINK); $s.TargetPath; $s.Arguments; $s.IconLocation; $s.Description", Some(&vars)).unwrap().stdout;
        println!("{read}");
        let lines: Vec<&str> = read.lines().map(str::trim).collect();
        assert!(Path::new(lines[0]).is_file());
        assert_eq!(lines[1], "--app=https://ps.puter.com/");
        assert!(Path::new(lines[2].trim_end_matches(",0")).is_file());
        assert_eq!(lines[3], pkg.description);
        fs::remove_dir_all(&dir).unwrap();
    }
}
