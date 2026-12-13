namespace PostFormateo;

internal sealed record BackupTarget(string Id, string Group, string Label, string Path, Func<string, bool, bool>? Include = null, bool Custom = false);
internal sealed record SavedTarget(string Id, string Group, string Label, string OriginalPath, bool Custom, bool Directory);
internal sealed record SavedFile(string Target, string Relative, long Length, string Sha256);
internal sealed record SavedFolder(string Target, string Relative);
internal sealed record Snapshot(int Version, DateTimeOffset Created, List<SavedTarget> Targets, List<SavedFile> Files, List<SavedFolder> Folders, List<string> Issues);

internal static class Backup
{
    internal const string Manifest = "respaldo.json";
    private static readonly string Home = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
    private static readonly string Roaming = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
    private static readonly string Local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    private static readonly string ProgramData = Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData);
    private static readonly string ProgramFiles = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
    private static readonly Guid SavedGames = new("4C5C32FF-BB9D-43B0-B5B4-2D72E54EAAA4");

    private static Func<string, bool, bool> Entries(params string[] names) =>
        (relative, _) => names.Contains(relative.Split(Path.DirectorySeparatorChar)[0], LocalFiles.Paths);

    private static bool LocalAIData(string relative, bool directory) =>
        !relative.Split(Path.DirectorySeparatorChar).Contains("logs", LocalFiles.Paths) &&
        (directory || !Path.GetExtension(relative).Equals(".gguf", StringComparison.OrdinalIgnoreCase));

    private static bool Chromium(string relative, bool folder)
    {
        var parts = relative.Split(Path.DirectorySeparatorChar);
        if (parts[0] != "Default" && !parts[0].StartsWith("Profile ", StringComparison.OrdinalIgnoreCase)) return false;
        if (parts.Length == 1) return folder;
        return new[] { "Bookmarks", "Bookmarks.bak", "Preferences", "History", "History-wal", "History-shm", "Favicons", "Extensions", "Custom Dictionary.txt" }.Contains(parts[1], LocalFiles.Paths);
    }

    private static bool Firefox(string relative, bool folder)
    {
        var parts = relative.Split(Path.DirectorySeparatorChar);
        if (parts.Length == 1) return folder && parts[0] == "Profiles" || !folder && parts[0] is "profiles.ini" or "installs.ini";
        if (parts.Length == 2) return folder;
        return new[] { "prefs.js", "user.js", "places.sqlite", "places.sqlite-wal", "places.sqlite-shm", "favicons.sqlite", "bookmarkbackups", "containers.json", "search.json.mozlz4", "extensions", "chrome" }.Contains(parts[2], LocalFiles.Paths);
    }

    internal static IReadOnlyList<BackupTarget> Catalog()
    {
        var codexHome = Environment.GetEnvironmentVariable("CODEX_HOME");
        if (string.IsNullOrWhiteSpace(codexHome) || !Path.IsPathFullyQualified(codexHome)) codexHome = Path.Combine(Home, ".codex");
        var webUi = Environment.GetEnvironmentVariable("DATA_DIR");
        if (string.IsNullOrWhiteSpace(webUi) || !Path.IsPathFullyQualified(webUi) || !File.Exists(Path.Combine(webUi, "webui.db")))
        {
            webUi = Path.Combine(Home, ".open-webui");
            if (!File.Exists(Path.Combine(webUi, "webui.db"))) webUi = Path.Combine(webUi, "data");
        }
        var paths = new List<BackupTarget>
        {
            new("lmstudio", "IA local", "LM Studio · conversaciones", Path.Combine(Home, @".lmstudio\conversations")),
            new("lmstudio-legacy", "IA local", "LM Studio · chats de versiones anteriores", Path.Combine(Home, @".cache\lm-studio\conversations")),
            new("lmstudio-presets", "IA local", "LM Studio · presets", Path.Combine(Home, @".lmstudio\config-presets")),
            new("jan-roaming", "IA local", "Jan · datos de usuario", Path.Combine(Roaming, @"Jan\data"), LocalAIData),
            new("jan-user", "IA local", "Jan · datos de versiones anteriores", Path.Combine(Home, "jan"), LocalAIData),
            new("gpt4all", "IA local", "GPT4All · chats locales", Path.Combine(Local, @"nomic.ai\GPT4All"), LocalAIData),
            new("gpt4all-settings", "IA local", "GPT4All · configuraciones", Path.Combine(Roaming, "nomic.ai")),
            new("ollama-history", "IA local", "Ollama CLI · historial", Path.Combine(Home, @".ollama\history")),
            new("chatbox", "IA local", "Chatbox · datos de usuario", Path.Combine(Roaming, "Chatbox"),
                Entries("Local Storage", "IndexedDB", "config.json", "data")),
            new("anythingllm", "IA local", "AnythingLLM Desktop · chats, documentos y ajustes", Path.Combine(Roaming, @"anythingllm-desktop\storage"), LocalAIData),
            new("openwebui", "IA local", "Open WebUI · carpeta de datos local", webUi, Custom: true),
            new("codex", "IA y editores", "Codex · historial, sesiones, configuración y skills", codexHome,
                Entries("sessions", "archived_sessions", "history.jsonl", "config.toml", "AGENTS.md", "skills", "rules", "memories")),
            new("claude", "IA y editores", "Claude Code · historial, proyectos y ajustes", Path.Combine(Home, ".claude"),
                Entries("history.jsonl", "projects", "settings.json", "CLAUDE.md", "skills", "commands", "agents")),
            new("claude-settings", "IA y editores", "Claude Code · configuración local", Path.Combine(Home, ".claude.json")),
            new("claude-desktop", "IA y editores", "Claude Desktop · configuración", Path.Combine(Roaming, @"Claude\claude_desktop_config.json")),
            new("vscode", "IA y editores", "VS Code · usuario, snippets y perfiles", Path.Combine(Roaming, @"Code\User"),
                Entries("settings.json", "keybindings.json", "snippets", "profiles", "tasks.json")),
            new("antigravity", "IA y editores", "Antigravity · preferencias del editor", Path.Combine(Roaming, @"Antigravity\User"),
                Entries("settings.json", "keybindings.json", "snippets", "profiles", "tasks.json")),
            new("chrome", "Navegadores", "Chrome · marcadores, historial, ajustes y extensiones", Path.Combine(Local, @"Google\Chrome\User Data"), Chromium),
            new("edge", "Navegadores", "Edge · marcadores, historial, ajustes y extensiones", Path.Combine(Local, @"Microsoft\Edge\User Data"), Chromium),
            new("brave", "Navegadores", "Brave · marcadores, historial, ajustes y extensiones", Path.Combine(Local, @"BraveSoftware\Brave-Browser\User Data"), Chromium),
            new("vivaldi", "Navegadores", "Vivaldi · marcadores, historial, ajustes y extensiones", Path.Combine(Local, @"Vivaldi\User Data"), Chromium),
            new("firefox", "Navegadores", "Firefox · perfiles, marcadores y ajustes", Path.Combine(Roaming, @"Mozilla\Firefox"), Firefox),
            new("hyperhdr", "Configuraciones", "HyperHDR · datos locales actuales", Path.Combine(Local, "HyperHDR")),
            new("hyperhdr-legacy", "Configuraciones", "HyperHDR · carpeta .hyperhdr", Path.Combine(Home, ".hyperhdr")),
            new("notepadpp", "Configuraciones", "Notepad++ · ajustes y pestañas sin guardar", Path.Combine(Roaming, "Notepad++")),
            new("mremoteng", "Configuraciones", "mRemoteNG · conexiones y ajustes", Path.Combine(Roaming, "mRemoteNG")),
            new("mobaxterm", "Configuraciones", "MobaXterm · configuración", Path.Combine(Roaming, @"MobaXterm\MobaXterm.ini")),
            new("mobaxterm-docs", "Configuraciones", "MobaXterm · configuración en Documentos", Path.Combine(UserFolders.Resolve(UserFolders.Definitions[2].Id), @"MobaXterm\MobaXterm.ini")),
            new("obsidian", "Configuraciones", "Obsidian · registro de bóvedas y preferencias", Path.Combine(Roaming, "obsidian"),
                Entries("obsidian.json", "Preferences")),
            new("vlc", "Configuraciones", "VLC · preferencias", Path.Combine(Roaming, "vlc")),
            // Streaming y contenido
            new("obs", "Streaming y diseño", "OBS Studio · escenas, perfiles y plugins", Path.Combine(Roaming, "obs-studio")),
            new("streamlabs", "Streaming y diseño", "Streamlabs Desktop · escenas y configuración", Path.Combine(Roaming, "slobs-client")),
            new("adobe-roaming", "Streaming y diseño", "Adobe · preferencias y presets (Photoshop, Premiere, AE, etc.)", Path.Combine(Roaming, "Adobe")),
            new("adobe-docs", "Streaming y diseño", "Adobe · perfiles y proyectos en Documentos", Path.Combine(UserFolders.Resolve(UserFolders.Definitions[2].Id), "Adobe")),
            // Impresión 3D
            new("bambustudio", "Impresión 3D", "Bambu Studio · impresoras, filamentos y perfiles", Path.Combine(Roaming, "BambuStudio")),
            new("orcaslicer", "Impresión 3D", "OrcaSlicer · impresoras, filamentos y perfiles", Path.Combine(Roaming, "OrcaSlicer")),
            new("cura", "Impresión 3D", "UltiMaker Cura · perfiles, máquinas y plugins", Path.Combine(Roaming, "cura")),
            new("prusaslicer", "Impresión 3D", "PrusaSlicer · perfiles de impresión y filamentos", Path.Combine(Roaming, "PrusaSlicer")),
            // Producción musical y audio
            new("flstudio", "Música y audio", "FL Studio · proyectos, presets y datos (Image-Line)", Path.Combine(UserFolders.Resolve(UserFolders.Definitions[2].Id), "Image-Line")),
            new("ableton", "Música y audio", "Ableton Live · preferencias y configuración", Path.Combine(Roaming, "Ableton")),
            new("ableton-lib", "Música y audio", "Ableton Live · User Library y proyectos", Path.Combine(UserFolders.Resolve(UserFolders.Definitions[2].Id), "Ableton")),
            new("reaper", "Música y audio", "REAPER · configuración, temas y presets", Path.Combine(Roaming, "REAPER")),
            new("audacity", "Música y audio", "Audacity · ajustes, macros y cadenas", Path.Combine(Roaming, "audacity")),
            new("voicemeeter", "Música y audio", "Voicemeeter · perfiles de audio (Documentos)", Path.Combine(UserFolders.Resolve(UserFolders.Definitions[2].Id), "Voicemeeter")),
            new("voicemeeter-xml", "Música y audio", "Voicemeeter · configuración predeterminada", Path.Combine(Roaming, "VoiceMeeterDefault.xml")),
            new("equalizer-apo", "Música y audio", "Equalizer APO / Peace EQ · perfiles de micrófono y audio", Path.Combine(ProgramFiles, @"EqualizerAPO\config")),
            new("nvidia-broadcast", "Música y audio", "NVIDIA Broadcast · ajustes de micrófono y cámara", Path.Combine(Local, @"NVIDIA Corporation\NVIDIA Broadcast")),
            new("elgato-wavelink", "Música y audio", "Elgato Wave Link · mixer, canales y filtros", Path.Combine(Roaming, @"Elgato\WaveLink")),
            new("fxsound", "Música y audio", "FxSound · ecualizador y presets de altavoces", Path.Combine(Roaming, "FxSound")),
            new("krisp", "Música y audio", "Krisp · ajustes de micrófono y reducción de ruido", Path.Combine(Local, "Krisp")),
            // Periféricos y RGB
            new("hyte-nexus", "Periféricos y RGB", "HYTE Nexus · canvas, fondos, media y ajustes", Path.Combine(Roaming, "HYTE Nexus"),
                Entries("bgs", "canvas", "user-media", "Local Storage", "IndexedDB", "config.json", "Preferences", "screentime.db", "discord-oauth-tokens.json", "steam-api-keys.json")),
            new("logitech-ghub", "Periféricos y RGB", "Logitech G HUB · perfiles, macros y ajustes", Path.Combine(Local, "LGHUB"),
                Entries("settings.db", "settings.json", "scripts", "icon_cache")),
            new("logi-options", "Periféricos y RGB", "Logi Options+ · perfiles de mouse y teclado", Path.Combine(Local, "LogiOptionsPlus"),
                Entries("settings.db", "settings.json", "macros")),
            new("corsair-icue5", "Periféricos y RGB", "Corsair iCUE 5 · perfiles RGB, macros y curvas", Path.Combine(Roaming, @"Corsair\CUE5")),
            new("corsair-icue4", "Periféricos y RGB", "Corsair iCUE 4 · perfiles y ajustes", Path.Combine(Roaming, @"Corsair\CUE")),
            new("razer-synapse", "Periféricos y RGB", "Razer Synapse · perfiles y configuración local", Path.Combine(Local, @"Razer\Synapse3")),
            new("hyperx-ngenuity", "Periféricos y RGB", "HyperX NGENUITY · perfiles y ajustes", Path.Combine(Local, @"Packages\33C30B79.HyperXNGenuity_0a78dr3hq0pvt\LocalState")),
            new("steelseries-gg", "Periféricos y RGB", "SteelSeries GG y Sonar · periféricos y mixer de audio", Path.Combine(ProgramData, @"SteelSeries\GG\db")),
            new("elgato-streamdeck", "Periféricos y RGB", "Elgato Stream Deck · perfiles, íconos y plugins", Path.Combine(Roaming, @"Elgato\StreamDeck")),
            new("openrgb", "Periféricos y RGB", "OpenRGB · perfiles de iluminación", Path.Combine(Roaming, "OpenRGB")),
            // Juegos de ritmo y packs de canciones
            new("clonehero-docs", "Juegos de ritmo", "Clone Hero · packs de canciones y perfiles (Documentos)", Path.Combine(UserFolders.Resolve(UserFolders.Definitions[2].Id), "Clone Hero")),
            new("clonehero-local", "Juegos de ritmo", "Clone Hero · puntajes y configuración", Path.Combine(Home, @"AppData\LocalLow\srylain Inc_\Clone Hero")),
            new("osu", "Juegos de ritmo", "osu! · Songs (beatmaps), Skins y puntajes", Path.Combine(Local, "osu!"),
                Entries("Songs", "Skins", "scores.db", "collection.db", "osu!.db", "Replays")),
            new("osu-lazer", "Juegos de ritmo", "osu!lazer · beatmaps, skins y datos", Path.Combine(Roaming, "osu")),
            new("yarg", "Juegos de ritmo", "YARG · perfiles y configuración", Path.Combine(Home, @"AppData\LocalLow\YARC\YARG")),
            new("savedgames", "Archivos personales", "Juegos guardados de Windows", UserFolders.Resolve(SavedGames))
        };
        paths.AddRange(UserFolders.Definitions.Select(folder => new BackupTarget(folder.Key, "Archivos personales", folder.Label, UserFolders.Resolve(folder.Id))));
        return paths;
    }

    internal static string Create(string baseDirectory, IReadOnlyList<BackupTarget> targets, Action<string> log, CancellationToken token)
    {
        var root = Path.Combine(LocalFiles.Full(baseDirectory), $"PostFormateo-{DateTime.Now:yyyy-MM-dd_HH-mm-ss}-{Guid.NewGuid().ToString("N")[..8]}");
        LocalFiles.PrepareDirectory(root);
        log("Carpeta del respaldo: " + root);
        var snapshot = new Snapshot(1, DateTimeOffset.Now, [], [], [], []);
        void Issue(string message) { snapshot.Issues.Add(message); log(message); }
        foreach (var target in targets)
        {
            token.ThrowIfCancellationRequested();
            log("Respaldando " + target.Label);
            try
            {
                var source = LocalFiles.Full(target.Path);
                LocalFiles.CheckPath(source);
                if (LocalFiles.Inside(source, root)) throw new IOException("El respaldo quedaría dentro de lo que querés copiar.");
                var attributes = LocalFiles.Attributes(source) ?? throw new IOException("La ruta ya no existe.");
                bool directory = attributes.HasFlag(FileAttributes.Directory);
                var data = LocalFiles.Child(Path.Combine(root, "datos"), target.Id);
                snapshot.Targets.Add(new(target.Id, target.Group, target.Label, source, target.Custom, directory));
                LocalFiles.PrepareDirectory(data);
                if (directory)
                {
                    foreach (var item in LocalFiles.Walk(source, target.Include ?? ((_, _) => true), Issue, token))
                    {
                        var relative = Path.GetRelativePath(source, item);
                        SaveItem(item, relative, Directory.Exists(item));
                    }
                }
                else SaveItem(source, "archivo", false);

                void SaveItem(string item, string relative, bool folder)
                {
                    try
                    {
                        var destination = LocalFiles.Child(data, relative);
                        if (folder)
                        {
                            LocalFiles.PrepareDirectory(destination);
                            snapshot.Folders.Add(new(target.Id, relative));
                            return;
                        }
                        var hash = LocalFiles.CopyVerified(item, destination, token);
                        snapshot.Files.Add(new(target.Id, relative, new FileInfo(destination).Length, hash));
                    }
                    catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { Issue(item + " — " + ex.Message); }
                }
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { Issue(target.Label + " — " + ex.Message); }
        }
        token.ThrowIfCancellationRequested();
        if (snapshot.Files.Count + snapshot.Folders.Count == 0 && snapshot.Targets.Count == 0)
            throw new IOException("No se pudo respaldar ninguna selección. Revisá la actividad: " + root);
        LocalFiles.WriteJson(Path.Combine(root, Manifest), snapshot);
        log($"Respaldo guardado · {snapshot.Files.Count:N0} archivos · {snapshot.Issues.Count:N0} incidencias.");
        log(root);
        return root;
    }

    internal static Snapshot Read(string root)
    {
        var snapshot = LocalFiles.ReadJson<Snapshot>(Path.Combine(LocalFiles.Full(root), Manifest));
        if (snapshot.Version != 1 || snapshot.Targets is null || snapshot.Files is null || snapshot.Folders is null || snapshot.Issues is null)
            throw new IOException("El formato de este respaldo no es compatible.");
        var targets = snapshot.Targets.ToDictionary(target => target.Id, LocalFiles.Paths);
        var entries = new HashSet<string>(LocalFiles.Paths);
        foreach (var target in snapshot.Targets)
            if (!System.Text.RegularExpressions.Regex.IsMatch(target.Id, @"^[a-zA-Z0-9_-]{1,64}$")) throw new IOException("Identificador de respaldo inválido.");
        foreach (var file in snapshot.Files)
        {
            CheckEntry(file.Target, file.Relative, false);
            if (file.Length < 0 || file.Sha256 is null || file.Sha256.Length != 64 || !file.Sha256.All(Uri.IsHexDigit))
                throw new IOException("Entrada de archivo inválida: " + file.Relative);
        }
        foreach (var folder in snapshot.Folders) CheckEntry(folder.Target, folder.Relative, true);
        return snapshot;

        void CheckEntry(string id, string relative, bool folder)
        {
            if (!targets.TryGetValue(id, out var target) || !target.Directory && (folder || relative != "archivo") ||
                !entries.Add(DataPath(root, id, relative)))
                throw new IOException("Entrada duplicada o inválida: " + relative);
        }
    }

    private static string DataPath(string root, string id, string relative) =>
        LocalFiles.Child(LocalFiles.Child(Path.Combine(root, "datos"), id), relative);

    internal static int Verify(string root, Snapshot snapshot, HashSet<string> ids, Action<string> log, CancellationToken token)
    {
        int errors = 0;
        int count = 0;
        foreach (var file in snapshot.Files.Where(file => ids.Contains(file.Target)))
        {
            token.ThrowIfCancellationRequested();
            try
            {
                var path = DataPath(root, file.Target, file.Relative);
                LocalFiles.CheckPath(path);
                if (new FileInfo(path).Length != file.Length || !LocalFiles.Paths.Equals(LocalFiles.Hash(path, token), file.Sha256))
                    throw new IOException("No coincide el tamaño o SHA-256.");
                count++;
            }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { errors++; log(file.Relative + " — " + ex.Message); }
        }
        foreach (var folder in snapshot.Folders.Where(folder => ids.Contains(folder.Target)))
        {
            token.ThrowIfCancellationRequested();
            var path = DataPath(root, folder.Target, folder.Relative);
            try { LocalFiles.CheckPath(path); if (!Directory.Exists(path)) throw new IOException("Falta la carpeta."); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { errors++; log(folder.Relative + " — " + ex.Message); }
        }
        log($"Verificación · {count:N0} archivos correctos · {errors:N0} errores de integridad.");
        foreach (var issue in snapshot.Issues) log("Incidencia al crear el respaldo: " + issue);
        return errors;
    }

    internal static string? RestoreDestination(SavedTarget target, IReadOnlyDictionary<string, BackupTarget> catalog) =>
        !target.Custom && catalog.TryGetValue(target.Id, out var current) ? current.Path : null;

    internal static int Restore(string root, Snapshot snapshot, Dictionary<string, string> selected, bool replace, Action<string> log, CancellationToken token)
    {
        if (Verify(root, snapshot, selected.Keys.ToHashSet(LocalFiles.Paths), log, token) > 0)
            throw new IOException("La selección contiene archivos dañados o faltantes.");

        int restored = 0, identical = 0, conflicts = 0, errors = 0;
        var selectedTargets = snapshot.Targets.Where(t => selected.ContainsKey(t.Id)).ToArray();
        var destinations = new HashSet<string>(LocalFiles.Paths);
        foreach (var target in selectedTargets)
        {
            var destination = LocalFiles.Full(selected[target.Id]);
            if (LocalFiles.Inside(root, destination) || LocalFiles.Inside(destination, root))
                throw new IOException("El destino se superpone con la carpeta del respaldo: " + destination);
            if (!destinations.Add(destination)) throw new IOException("Dos elementos tienen el mismo destino: " + destination);
            LocalFiles.CheckPath(destination);
        }
        var stamp = $"anterior-{DateTime.Now:yyyyMMdd-HHmmss}-{Guid.NewGuid().ToString("N")[..6]}";
        foreach (var target in selectedTargets)
        {
            token.ThrowIfCancellationRequested();
            var destination = LocalFiles.Full(selected[target.Id]);
            log("Restaurando " + target.Label + " → " + destination);
            if (target.Directory) Attempt(destination, () => LocalFiles.PrepareDirectory(destination));
            foreach (var folder in snapshot.Folders.Where(folder => folder.Target == target.Id))
            {
                token.ThrowIfCancellationRequested();
                Attempt(folder.Relative, () => LocalFiles.PrepareDirectory(LocalFiles.Child(destination, folder.Relative)));
            }
            foreach (var file in snapshot.Files.Where(file => file.Target == target.Id))
            {
                token.ThrowIfCancellationRequested();
                Attempt(file.Relative, () =>
                {
                    var to = target.Directory ? LocalFiles.Child(destination, file.Relative) : destination;
                    LocalFiles.CheckPath(to);
                    string? previous = null;
                    if (File.Exists(to))
                    {
                        if (LocalFiles.Paths.Equals(file.Sha256, LocalFiles.Hash(to, token))) { identical++; return; }
                        if (!replace) { conflicts++; log("Conservado por conflicto: " + to); return; }
                        previous = to + ".postformateo-" + stamp + ".bak";
                    }
                    LocalFiles.CopyVerified(DataPath(root, target.Id, file.Relative), to, token, file.Sha256, previous);
                    restored++;
                    if (previous != null) log("Copia del archivo anterior: " + previous);
                });
            }
        }
        log($"Restauración · {restored:N0} copiados · {identical:N0} idénticos · {conflicts:N0} conflictos conservados · {errors:N0} errores.");
        return errors + conflicts;

        void Attempt(string name, Action action)
        {
            try { action(); }
            catch (Exception ex) when (ex is IOException or UnauthorizedAccessException) { errors++; log(name + " — " + ex.Message); }
        }
    }
}
