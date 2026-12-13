using System.IO.Compression;
using System.Net;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Text.RegularExpressions;

namespace PostFormateo;

internal enum PackageSource { WinGet, GitHub, Official, Store }
internal sealed record AppPackage(string Name, string Group, PackageSource Source, string Id, string Page, string? Asset = null, string? ArmAsset = null, bool Portable = false);
internal sealed record DownloadAsset(string Version, string Name, Uri Url, string? Sha256, string[] Hosts);

internal static class Downloads
{
    private static readonly HttpClient Http = new(new HttpClientHandler { AllowAutoRedirect = false }) { Timeout = TimeSpan.FromSeconds(45) };
    static Downloads() => Http.DefaultRequestHeaders.UserAgent.ParseAdd("PostFormateo/1.0");
    internal static bool Arm => RuntimeInformation.OSArchitecture == Architecture.Arm64;
    internal static string? WinGet
    {
        get
        {
            var path = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Microsoft\WindowsApps\winget.exe");
            return File.Exists(path) ? path : null;
        }
    }

    internal static readonly AppPackage[] Catalog =
    [
        // Hardware y monitoreo
        new("NVCleanstall", "Hardware", PackageSource.WinGet, "TechPowerUp.NVCleanstall", "https://www.techpowerup.com/nvcleanstall/"),
        new("MSI Afterburner", "Hardware", PackageSource.WinGet, "Guru3D.Afterburner", "https://www.msi.com/Landing/afterburner/graphics-cards"),
        new("RivaTuner Statistics Server (RTSS)", "Hardware", PackageSource.WinGet, "Guru3D.RTSS", "https://www.guru3d.com/download/rtss-rivatuner-statistics-server-download/"),
        new("GPU Task Manager", "Hardware", PackageSource.GitHub, "shanselman/gputaskman", "https://github.com/shanselman/gputaskman/releases/latest",
            @"^gputaskman-.+-windows-x64\.zip$", @"^gputaskman-.+-windows-arm64\.zip$", true),
        new("HyperHDR", "Hardware", PackageSource.GitHub, "awawa-dev/HyperHDR", "https://github.com/awawa-dev/HyperHDR/releases/latest",
            @"^HyperHDR-.+-Windows-(AMD64|x64)\.exe$"),
        // Periféricos y RGB
        new("HYTE Nexus", "Periféricos y RGB", PackageSource.Official, "hyte-nexus", "https://hyte.com/nexus/releases"),
        new("Logitech G HUB", "Periféricos y RGB", PackageSource.WinGet, "Logitech.GHUB", "https://www.logitechg.com/es-ar/innovation/g-hub.html"),
        new("Logi Options+", "Periféricos y RGB", PackageSource.WinGet, "Logitech.OptionsPlus", "https://www.logitech.com/es-ar/software/logi-options-plus.html"),
        new("Corsair iCUE 5", "Periféricos y RGB", PackageSource.WinGet, "Corsair.iCUE.5", "https://www.corsair.com/us/en/s/icue"),
        new("SteelSeries GG (Sonar)", "Periféricos y RGB", PackageSource.WinGet, "SteelSeries.GG", "https://steelseries.com/gg"),
        new("Elgato Stream Deck", "Periféricos y RGB", PackageSource.WinGet, "Elgato.StreamDeck", "https://www.elgato.com/downloads"),
        new("OpenRGB", "Periféricos y RGB", PackageSource.WinGet, "OpenRGB.OpenRGB", "https://openrgb.org/"),
        // Juegos y ritmo
        new("Steam", "Juegos", PackageSource.WinGet, "Valve.Steam", "https://store.steampowered.com/about/"),
        new("Epic Games Launcher", "Juegos", PackageSource.WinGet, "EpicGames.EpicGamesLauncher", "https://store.epicgames.com/download"),
        new("League of Legends (LAS)", "Juegos", PackageSource.WinGet, "RiotGames.LeagueOfLegends.LA2", "https://www.leagueoflegends.com/es-ar/download/"),
        new("Clone Hero", "Juegos", PackageSource.WinGet, "CloneHeroTeam.CloneHero", "https://clonehero.net/"),
        new("osu!", "Juegos", PackageSource.WinGet, "ppy.osu", "https://osu.ppy.sh/home/download"),
        new("CurseForge", "Juegos", PackageSource.WinGet, "Overwolf.CurseForge", "https://www.curseforge.com/download/app"),
        // Navegadores
        new("Google Chrome", "Navegadores", PackageSource.WinGet, "Google.Chrome", "https://www.google.com/chrome/"),
        new("Brave", "Navegadores", PackageSource.WinGet, "Brave.Brave", "https://brave.com/download/"),
        new("Vivaldi", "Navegadores", PackageSource.WinGet, "Vivaldi.Vivaldi", "https://vivaldi.com/download/"),
        new("Mozilla Firefox", "Navegadores", PackageSource.WinGet, "Mozilla.Firefox", "https://www.mozilla.org/firefox/new/"),
        // IA
        new("Claude Desktop", "IA", PackageSource.WinGet, "Anthropic.Claude", "https://claude.com/download"),
        new("Codex CLI", "IA", PackageSource.WinGet, "OpenAI.Codex", "https://github.com/openai/codex/releases/latest"),
        new("ChatGPT para Windows · Codex gráfico", "IA", PackageSource.WinGet, "OpenAI.ChatGPT", "https://chatgpt.com/download/"),
        new("Google Antigravity", "IA", PackageSource.WinGet, "Google.Antigravity", "https://antigravity.google/download"),
        new("LM Studio", "IA", PackageSource.WinGet, "ElementLabs.LMStudio", "https://lmstudio.ai/"),
        new("Jan", "IA", PackageSource.WinGet, "Jan.Jan", "https://jan.ai/"),
        new("GPT4All", "IA", PackageSource.WinGet, "nomic.gpt4all", "https://www.nomic.ai/gpt4all"),
        new("Ollama", "IA", PackageSource.WinGet, "Ollama.Ollama", "https://ollama.com/download"),
        new("Chatbox", "IA", PackageSource.WinGet, "Bin-Huang.Chatbox", "https://chatboxai.app/"),
        new("Capy", "IA", PackageSource.Official, "capy", "https://capy.ai/download"),
        // Streaming y diseño
        new("OBS Studio", "Streaming y diseño", PackageSource.WinGet, "OBSProject.OBSStudio", "https://obsproject.com/download"),
        new("Streamlabs Desktop", "Streaming y diseño", PackageSource.WinGet, "Streamlabs.Streamlabs", "https://streamlabs.com/"),
        new("Adobe Creative Cloud", "Streaming y diseño", PackageSource.WinGet, "Adobe.CreativeCloud", "https://creativecloud.adobe.com/apps/download/creative-cloud"),
        // Impresión 3D
        new("Bambu Studio", "Impresión 3D", PackageSource.WinGet, "Bambulab.Bambustudio", "https://bambulab.com/en/download/studio"),
        new("OrcaSlicer", "Impresión 3D", PackageSource.WinGet, "SoftFever.OrcaSlicer", "https://github.com/SoftFever/OrcaSlicer/releases/latest"),
        new("UltiMaker Cura", "Impresión 3D", PackageSource.WinGet, "Ultimaker.Cura", "https://ultimaker.com/software/ultimaker-cura/"),
        new("PrusaSlicer", "Impresión 3D", PackageSource.WinGet, "Prusa3D.PrusaSlicer", "https://www.prusa3d.com/page/prusaslicer_424/"),
        // Música y multimedia
        new("VLC", "Multimedia", PackageSource.WinGet, "VideoLAN.VLC", "https://www.videolan.org/vlc/"),
        new("Apple Music", "Multimedia", PackageSource.Store, "9PFHDD62MXS1", "https://apps.microsoft.com/detail/9PFHDD62MXS1"),
        new("Spotifast", "Multimedia", PackageSource.GitHub, "crmne/spotifast", "https://spotifast.rocks/",
            @"^spotifast-.+-x86_64-pc-windows-msvc\.msi$", @"^spotifast-.+-aarch64-pc-windows-msvc\.msi$"),
        new("ytm-rs", "Multimedia", PackageSource.GitHub, "grapedjuice/ytm-rs", "https://github.com/grapedjuice/ytm-rs/releases/latest",
            @"^ytm-rs-setup-[\d.]+(?:-x64)?\.exe$", @"^ytm-rs-setup-[\d.]+-arm64\.exe$"),
        new("REAPER", "Música y audio", PackageSource.WinGet, "Cockos.REAPER", "https://www.reaper.fm/download.php"),
        new("Audacity", "Música y audio", PackageSource.WinGet, "Audacity.Audacity", "https://www.audacityteam.org/download/"),
        new("Voicemeeter", "Música y audio", PackageSource.WinGet, "VB-Audio.Voicemeeter", "https://vb-audio.com/Voicemeeter/"),
        new("Elgato Wave Link", "Música y audio", PackageSource.WinGet, "Elgato.WaveLink", "https://www.elgato.com/downloads"),
        new("FxSound", "Música y audio", PackageSource.WinGet, "FxSound.FxSound", "https://www.fxsound.com/download"),
        // Comunidad, edición, conexiones y herramientas
        new("Discord", "Comunidad", PackageSource.WinGet, "Discord.Discord", "https://discord.com/download"),
        new("Root", "Comunidad", PackageSource.Official, "root", "https://www.rootapp.com/download"),
        new("Visual Studio Code", "Edición", PackageSource.WinGet, "Microsoft.VisualStudioCode", "https://code.visualstudio.com/download"),
        new("Notepad++", "Edición", PackageSource.WinGet, "Notepad++.Notepad++", "https://notepad-plus-plus.org/downloads/"),
        new("Obsidian", "Edición", PackageSource.WinGet, "Obsidian.Obsidian", "https://obsidian.md/download"),
        new("DBeaver Community", "Desarrollo", PackageSource.WinGet, "DBeaver.DBeaver.Community", "https://dbeaver.io/download/"),
        new("Bruno", "Desarrollo", PackageSource.WinGet, "Bruno.Bruno", "https://www.usebruno.com/downloads"),
        new("Postman", "Desarrollo", PackageSource.WinGet, "Postman.Postman", "https://www.postman.com/downloads/"),
        new("mRemoteNG", "Conexiones", PackageSource.WinGet, "mRemoteNG.mRemoteNG", "https://github.com/mRemoteNG/mRemoteNG/releases"),
        new("MobaXterm", "Conexiones", PackageSource.WinGet, "Mobatek.MobaXterm", "https://mobaxterm.mobatek.net/download.html"),
        new("WinSCP", "Conexiones", PackageSource.WinGet, "WinSCP.WinSCP", "https://winscp.net/eng/download.php"),
        new("WireGuard", "Conexiones", PackageSource.WinGet, "WireGuard.WireGuard", "https://www.wireguard.com/install/"),
        new("WinRAR", "Herramientas", PackageSource.WinGet, "RARLab.WinRAR", "https://www.rarlab.com/download.htm"),
        new("JDownloader 2", "Herramientas", PackageSource.WinGet, "AppWork.JDownloader", "https://jdownloader.org/download/index"),
        new("Deluge", "Herramientas", PackageSource.WinGet, "DelugeTeam.Deluge", "https://dev.deluge-torrent.org/wiki/Download"),
        new("rustyfiles", "Herramientas", PackageSource.GitHub, "gelenmedya/rustyfiles", "https://www.rustyfiles.com/",
            @"^rustyfiles-win-Setup\.exe$", @"^rustyfiles-win-arm64-Setup\.exe$")
    ];

    private static async Task<HttpResponseMessage> Request(Uri url, string[] hosts, bool stream, CancellationToken token)
    {
        for (int redirects = 0; redirects <= 6; redirects++)
        {
            if (url.Scheme != "https" || !url.IsDefaultPort || url.UserInfo.Length != 0 || !hosts.Contains(url.Host, LocalFiles.Paths))
                throw new IOException("El servidor redirigió a un origen no previsto: " + url.Host);
            var response = await Http.GetAsync(url, stream ? HttpCompletionOption.ResponseHeadersRead : HttpCompletionOption.ResponseContentRead, token);
            if ((int)response.StatusCode is >= 300 and < 400 && response.Headers.Location is Uri next)
            {
                url = new Uri(url, next);
                response.Dispose();
                continue;
            }
            if (response.IsSuccessStatusCode) return response;
            var status = response.StatusCode;
            response.Dispose();
            throw new IOException($"HTTP {(int)status} ({status}) en {url.Host}.");
        }
        throw new IOException("El servidor devolvió demasiadas redirecciones.");
    }

    internal static async Task<JsonDocument> Query(string url, string[] hosts, CancellationToken ct)
    {
        using var response = await Request(new Uri(url), hosts, false, ct);
        return JsonDocument.Parse(await response.Content.ReadAsStringAsync(ct));
    }

    internal static async Task<DownloadAsset> GitHub(AppPackage package, CancellationToken token)
    {
        string? pattern = Arm ? package.ArmAsset : package.Asset;
        if (pattern == null) throw new IOException("No hay un instalador nativo previsto para esta arquitectura.");
        using var release = await Query($"https://api.github.com/repos/{package.Id}/releases/latest", ["api.github.com"], token);
        var tag = release.RootElement.GetProperty("tag_name").GetString()!;
        foreach (var file in release.RootElement.GetProperty("assets").EnumerateArray())
        {
            var name = file.GetProperty("name").GetString()!;
            if (!Regex.IsMatch(name, pattern, RegexOptions.IgnoreCase, TimeSpan.FromSeconds(1))) continue;
            var digest = file.TryGetProperty("digest", out var value) ? value.GetString() : null;
            if (digest == null || !Regex.IsMatch(digest, "^sha256:[0-9a-fA-F]{64}$"))
                throw new IOException("GitHub no publica un SHA-256 para este archivo. Revisá la página de la publicación.");
            var url = new Uri(file.GetProperty("browser_download_url").GetString()!);
            if (!url.Host.Equals("github.com", StringComparison.OrdinalIgnoreCase) ||
                !url.AbsolutePath.StartsWith($"/{package.Id}/releases/download/", StringComparison.OrdinalIgnoreCase))
                throw new IOException("La publicación no coincide con el repositorio del catálogo.");
            return new(tag, name, url, digest[7..], ["github.com", "release-assets.githubusercontent.com", "objects.githubusercontent.com"]);
        }
        throw new IOException("La publicación estable no contiene el instalador de Windows esperado. Revisá el sitio oficial.");
    }

    private static async Task<DownloadAsset> Official(AppPackage package, CancellationToken token) => package.Id switch
    {
        "capy" when !Arm => new("Canal estable", "Capy-Setup.exe", new("https://capy.ai/download/windows"), null, ["capy.ai", "downloads.capy.ai"]),
        "capy" => throw new IOException("Capy publica un instalador para Windows x64. Consultá las opciones en su sitio oficial."),
        "root" => new("Canal estable", "Root-win-Setup.exe", new($"https://installer.rootapp.com/installer/Windows/{(Arm ? "Arm64" : "X64")}/Root-win-Setup.exe"),
            null, ["installer.rootapp.com"]),
        "hyte-nexus" => await HyteNexus(token),
        _ => throw new IOException("Origen oficial desconocido.")
    };

    internal static async Task<DownloadAsset> HyteNexus(CancellationToken token)
    {
        using var resp = await Request(new("https://hyte.com/nexus/releases"), ["hyte.com", "www.hyte.com"], false, token);
        var html = await resp.Content.ReadAsStringAsync(token);
        var match = Regex.Match(html, @"https://prod\.hyte\.com/HYTE(?:%20|\+)Nexus(?:%20|\+)Setup(?:%20|\+)([\d.]+)\.exe", RegexOptions.IgnoreCase);
        if (!match.Success) throw new IOException("No se encontró el instalador oficial de HYTE Nexus. Revisá hyte.com/nexus/releases.");
        var ver = match.Groups[1].Value;
        return new(ver, $"HYTE-Nexus-Setup-{ver}.exe", new(match.Value), null, ["prod.hyte.com"]);
    }

    internal static async Task<string> Save(DownloadAsset asset, string folder, Action<string> log, CancellationToken token)
    {
        folder = LocalFiles.Full(folder);
        LocalFiles.PrepareDirectory(folder);
        var path = LocalFiles.Child(folder, asset.Name);
        LocalFiles.CheckPath(path);
        if (asset.Sha256 != null && File.Exists(path) && LocalFiles.Paths.Equals(LocalFiles.Hash(path, token), asset.Sha256))
        {
            log("Archivo existente verificado: " + path);
            return path;
        }
        // Keep previous installers available if a publisher reuses the same filename.
        if (File.Exists(path))
            path = Path.Combine(folder, Path.GetFileNameWithoutExtension(path) + "-" + Guid.NewGuid().ToString("N")[..8] + Path.GetExtension(path));
        var temporary = path + "." + Guid.NewGuid().ToString("N") + ".part";
        try
        {
            using var response = await Request(asset.Url, asset.Hosts, true, token);
            var contentType = response.Content.Headers.ContentType?.MediaType;
            if (contentType is "text/html" or "application/json") throw new IOException("El sitio devolvió una página en lugar del instalador.");
            await using (var input = await response.Content.ReadAsStreamAsync(token))
            await using (var output = new FileStream(temporary, FileMode.CreateNew, FileAccess.Write, FileShare.None, 256 * 1024, useAsync: true))
            {
                using var timeout = CancellationTokenSource.CreateLinkedTokenSource(token);
                timeout.CancelAfter(TimeSpan.FromMinutes(30));
                var buffer = new byte[256 * 1024];
                long total = 0;
                long nextReport = 64 * 1024 * 1024;
                int length;
                while ((length = await input.ReadAsync(buffer, timeout.Token)) > 0)
                {
                    await output.WriteAsync(buffer.AsMemory(0, length), timeout.Token);
                    total += length;
                    if (total >= nextReport) { log($"{asset.Name} · {total / (1024 * 1024):N0} MB"); nextReport += 64 * 1024 * 1024; }
                }
                if (total == 0 || response.Content.Headers.ContentLength is long advertised && advertised != total)
                    throw new IOException("La descarga está incompleta.");
                output.Flush(true);
            }
            if (asset.Sha256 != null)
            {
                if (!LocalFiles.Paths.Equals(asset.Sha256, LocalFiles.Hash(temporary, token)))
                    throw new IOException("SHA-256 no coincide con el publicado.");
            }
            else if (Path.GetExtension(path).Equals(".exe", StringComparison.OrdinalIgnoreCase))
            {
                using var image = File.OpenRead(temporary);
                if (image.ReadByte() != 'M' || image.ReadByte() != 'Z') throw new IOException("La descarga no es un ejecutable de Windows.");
            }
            token.ThrowIfCancellationRequested();
            File.Move(temporary, path, false);
            log((asset.Sha256 != null ? "SHA-256 verificado · " : "Desde el sitio oficial · ") + path);
            return path;
        }
        finally { File.Delete(temporary); }
    }

    internal static async Task<int> Packages(IEnumerable<AppPackage> packages, string? folder, bool install, Action<string> log, CancellationToken token)
    {
        int errors = 0;
        foreach (var package in packages)
        {
            token.ThrowIfCancellationRequested();
            log(package.Name);
            try
            {
                if (package.Source == PackageSource.Store)
                {
                    if (!install)
                    {
                        log("Aplicación de Microsoft Store · abrí el enlace «Sitio» o elegí «Instalar o actualizar» para instalarla con WinGet.");
                        continue;
                    }
                    var winget = WinGet ?? throw new IOException("Falta WinGet. Instalá o actualizá App Installer desde Microsoft Store.");
                    string[] args = ["install", "--id", package.Id, "--exact", "--source", "msstore",
                        "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"];
                    var result = await Commands.Run(winget, args, token);
                    if (result.Code == unchecked((int)0x8A15002B)) log("Ya está instalada y Microsoft Store no ofrece una actualización aplicable.");
                    else log(Commands.Require(result));
                    continue;
                }
                if (package.Source == PackageSource.WinGet)
                {
                    var winget = WinGet ?? throw new IOException("Falta WinGet. Instalá o actualizá App Installer desde Microsoft Store.");
                    string[] args = [install ? "install" : "download", "--id", package.Id, "--exact", "--source", "winget",
                        "--accept-package-agreements", "--accept-source-agreements", "--disable-interactivity"];
                    if (!install)
                    {
                        var output = LocalFiles.Child(folder!, package.Id);
                        LocalFiles.PrepareDirectory(output);
                        args = [.. args, "--download-directory", output];
                    }
                    var result = await Commands.Run(winget, args, token);
                    if (result.Code == unchecked((int)0x8A15002B) && install) log("Ya está instalada y WinGet no ofrece una actualización aplicable.");
                    else log(Commands.Require(result));
                    continue;
                }
                var asset = package.Source == PackageSource.GitHub ? await GitHub(package, token) : await Official(package, token);
                log("Versión · " + asset.Version);
                var cache = folder ?? Path.Combine(LocalFiles.State, "Instaladores");
                var outputFolder = LocalFiles.Child(cache, package.Id.Replace('/', '-'));
                var path = await Save(asset, outputFolder, log, token);
                if (!install) continue;
                if (package.Portable)
                {
                    var portable = LocalFiles.Child(Path.Combine(LocalFiles.State, "Portables"), package.Id.Replace('/', '-'));
                    LocalFiles.PrepareDirectory(portable);
                    var version = LocalFiles.Child(portable, asset.Version);
                    LocalFiles.CheckPath(version);
                    if (!Directory.Exists(version))
                    {
                        var staged = LocalFiles.Child(portable, ".extraccion-" + Guid.NewGuid().ToString("N"));
                        try { ZipFile.ExtractToDirectory(path, staged); Directory.Move(staged, version); }
                        finally { if (Directory.Exists(staged)) Directory.Delete(staged, true); }
                    }
                    log("Versión portable lista en " + version);
                    continue;
                }
                if (package.Source == PackageSource.Official)
                {
                    log("Instalación manual · abrí la carpeta indicada para ejecutar el instalador oficial.");
                    continue;
                }
                token.ThrowIfCancellationRequested();
                await Install(path, token);
                log("Instalador finalizado.");
            }
            catch (Exception ex) when (ex is not OperationCanceledException || !token.IsCancellationRequested)
            {
                errors++;
                log(package.Name + " — " + ex.Message);
            }
        }
        return errors;
    }

    private static async Task Install(string path, CancellationToken token)
    {
        if (Path.GetExtension(path).Equals(".msi", StringComparison.OrdinalIgnoreCase))
        {
            // MSI UI runs without redirecting through a command interpreter.
            var args = new System.Diagnostics.ProcessStartInfo(Commands.Tool("msiexec.exe")) { UseShellExecute = true };
            args.ArgumentList.Add("/i");
            args.ArgumentList.Add(path);
            args.ArgumentList.Add("/norestart");
            await WaitForInstaller(args);
        }
        else await WaitForInstaller(new(path) { UseShellExecute = true, WorkingDirectory = Path.GetDirectoryName(path)! });

        async Task WaitForInstaller(System.Diagnostics.ProcessStartInfo start)
        {
            token.ThrowIfCancellationRequested();
            using var process = System.Diagnostics.Process.Start(start) ?? throw new IOException("No se pudo iniciar el instalador.");
            await process.WaitForExitAsync();
            if (process.ExitCode == 3010) return;
            if (process.ExitCode != 0) throw new IOException($"El instalador devolvió el código {process.ExitCode}.");
        }
    }
}
