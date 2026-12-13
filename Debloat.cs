using System.Text.Json;
using Microsoft.Win32;

namespace PostFormateo;

internal sealed record DebloatRule(
    string Id,
    string Group,
    string Label,
    string Description,
    bool RequiresAdmin,
    string[] Presets,
    Func<bool> IsActive,
    Func<CancellationToken, Task<string>> Apply,
    Func<CancellationToken, Task<string>> Revert);

internal sealed record DebloatSavedValue(string Key, string? Value, string Kind);

internal static class Debloat
{
    private static readonly string JournalPath = Path.Combine(LocalFiles.State, "debloat-estado.json");

    internal static readonly DebloatRule[] Rules =
    [
        // === TELEMETRÍA Y PRIVACIDAD ===
        new(
            "telemetry-policy", "Telemetría y privacidad", "Desactivar telemetría de Windows",
            "Limita la recolección de datos diagnósticos por política (AllowTelemetry=0) y desactiva avisos de comentarios.",
            true, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry") == 0,
            _ => Task.FromResult(ApplyRegistryBatch("telemetry-policy", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", 0),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "DoNotShowFeedbackNotifications", 1),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowDesktopAnalyticsProcessing", 0),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Siuf\Rules", "NumberOfSIUFInPeriod", 0)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("telemetry-policy"))
        ),
        new(
            "telemetry-tasks", "Telemetría y privacidad", "Desactivar tareas programadas de telemetría",
            "Deshabilita Microsoft Compatibility Appraiser, ProgramDataUpdater, Consolidator y UsbCeip (WinUtil / Win11Debloat).",
            true, ["recommended", "gaming", "privacy"],
            () => CheckScheduledTaskDisabled(@"\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser"),
            ct => SetTelemetryTasks(disable: true, ct),
            ct => SetTelemetryTasks(disable: false, ct)
        ),
        new(
            "advertising-id", "Telemetría y privacidad", "Desactivar ID de publicidad e historial de actividad",
            "Desactiva el identificador de anuncios, experiencias personalizadas con datos de diagnóstico y el feed de actividad.",
            false, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled") == 0
               && ReadDword(RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled") == 0,
            _ => Task.FromResult(ApplyRegistryBatch("advertising-id", [
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", 0),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", 0),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced", "Start_TrackProgs", 0),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\InputPersonalization", "RestrictImplicitInkCollection", 1),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\InputPersonalization", "RestrictImplicitTextCollection", 1)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("advertising-id"))
        ),
        new(
            "consumer-features", "Telemetría y privacidad", "Bloquear apps patrocinadas de Windows (Consumer Features)",
            "Evita que Windows descargue e instale automáticamente juegos o aplicaciones promocionales en segundo plano.",
            true, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableWindowsConsumerFeatures") == 1,
            _ => Task.FromResult(ApplyRegistryBatch("consumer-features", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableWindowsConsumerFeatures", 1),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableSoftLanding", 1),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\CloudContent", "DisableCloudOptimizedContent", 1)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("consumer-features"))
        ),
        new(
            "activity-history", "Telemetría y privacidad", "Desactivar envío de historial de actividad a Microsoft",
            "Impide la publicación y carga del historial de actividades del equipo a la nube.",
            true, ["recommended", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities") == 0,
            _ => Task.FromResult(ApplyRegistryBatch("activity-history", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\System", "EnableActivityFeed", 0),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", 0),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\System", "UploadUserActivities", 0)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("activity-history"))
        ),

        // === IA Y BLOATWARE DE WINDOWS 11 ===
        new(
            "disable-copilot", "IA y Bloatware", "Desactivar Microsoft Copilot",
            "Deshabilita Copilot en Windows 11 por política de usuario y equipo.",
            true, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot") == 1,
            _ => Task.FromResult(ApplyRegistryBatch("disable-copilot", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1),
                (RegistryHive.CurrentUser, @"SOFTWARE\Policies\Microsoft\Windows\WindowsCopilot", "TurnOffWindowsCopilot", 1)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("disable-copilot"))
        ),
        new(
            "disable-recall", "IA y Bloatware", "Desactivar Windows Recall (capturas IA)",
            "Bloquea el análisis de pantalla de Recall en Windows 11 24H2+ para proteger privacidad y recursos.",
            true, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis") == 1,
            _ => Task.FromResult(ApplyRegistryBatch("disable-recall", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "AllowRecallEnablement", 0),
                (RegistryHive.CurrentUser, @"SOFTWARE\Policies\Microsoft\Windows\WindowsAI", "DisableAIDataAnalysis", 1)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("disable-recall"))
        ),
        new(
            "disable-widgets", "IA y Bloatware", "Desactivar Widgets y Noticias",
            "Desactiva el panel de Widgets y el feed de noticias en segundo plano de la barra de tareas.",
            true, ["recommended", "gaming"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests") == 0,
            _ => Task.FromResult(ApplyRegistryBatch("disable-widgets", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Dsh", "AllowNewsAndInterests", 0)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("disable-widgets"))
        ),
        new(
            "disable-bing-search", "IA y Bloatware", "Quitar búsqueda web de Bing en Inicio",
            "Hace que la búsqueda del menú Inicio busque solo archivos y programas locales (más rápida y sin resultados web).",
            false, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.CurrentUser, @"SOFTWARE\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions") == 1,
            _ => Task.FromResult(ApplyRegistryBatch("disable-bing-search", [
                (RegistryHive.CurrentUser, @"SOFTWARE\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", 1),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Search", "BingSearchEnabled", 0)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("disable-bing-search"))
        ),
        new(
            "edge-debloat", "IA y Bloatware", "Optimizar Microsoft Edge (sin segundo plano ni telemetría)",
            "Desactiva Startup Boost, ejecución en segundo plano, barra lateral y asistente de compras de Edge.",
            true, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled") == 0
               && ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled") == 0,
            _ => Task.FromResult(ApplyRegistryBatch("edge-debloat", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Edge", "StartupBoostEnabled", 0),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Edge", "BackgroundModeEnabled", 0),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Edge", "HubsSidebarEnabled", 0),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Edge", "EdgeShoppingAssistantEnabled", 0),
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Edge", "DiagnosticData", 0)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("edge-debloat"))
        ),

        // === RENDIMIENTO Y GAMING ===
        new(
            "ultimate-power", "Rendimiento y gaming", "Activar plan de energía Máximo Rendimiento",
            "Desbloquea y activa el esquema Ultimate Performance de Windows para reducir micro-tirones y latencia.",
            true, ["gaming"],
            IsUltimatePowerActive,
            ct => SetPowerPlan(ultimate: true, ct),
            ct => SetPowerPlan(ultimate: false, ct)
        ),
        new(
            "game-dvr-full", "Rendimiento y gaming", "Desactivar Xbox Game DVR a nivel de sistema",
            "Deshabilita la captura y overlay de Game DVR para evitar caída de FPS y overhead de GPU.",
            true, ["recommended", "gaming"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR") == 0,
            _ => Task.FromResult(ApplyRegistryBatch("game-dvr-full", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\GameDVR", "AllowGameDVR", 0),
                (RegistryHive.CurrentUser, @"System\GameConfigStore", "GameDVR_Enabled", 0),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", 0)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("game-dvr-full"))
        ),
        new(
            "game-mode", "Rendimiento y gaming", "Activar Modo de Juego (Game Mode)",
            "Prioriza recursos de CPU/GPU para juegos activos y pausa notificaciones/actualizaciones durante partidas.",
            false, ["recommended", "gaming"],
            () => ReadDword(RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\GameBar", "AutoGameModeEnabled") == 1,
            _ => Task.FromResult(ApplyRegistryBatch("game-mode", [
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\GameBar", "AutoGameModeEnabled", 1),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\GameBar", "AllowAutoGameMode", 1)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("game-mode"))
        ),
        new(
            "background-apps", "Rendimiento y gaming", "Bloquear apps UWP en segundo plano",
            "Evita que las aplicaciones de Microsoft Store consuman RAM y CPU cuando no están abiertas.",
            true, ["gaming"],
            () => ReadDword(RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground") == 2,
            _ => Task.FromResult(ApplyRegistryBatch("background-apps", [
                (RegistryHive.LocalMachine, @"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy", "LetAppsRunInBackground", 2),
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", "GlobalUserDisabled", 1)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("background-apps"))
        ),
        new(
            "disable-hibernation", "Rendimiento y gaming", "Desactivar hibernación (libera espacio en SSD)",
            "Ejecuta powercfg /h off para eliminar hiberfil.sys y recuperar varios GB en el disco de Windows (no afecta Suspensión).",
            true, ["gaming"],
            () => !File.Exists(Path.Combine(Path.GetPathRoot(Environment.SystemDirectory)!, "hiberfil.sys")),
            async ct => { Commands.Require(await Commands.Run(Commands.Tool("powercfg.exe"), ["/h", "off"], ct)); return "Hibernación desactivada (hiberfil.sys liberado)."; },
            async ct => { Commands.Require(await Commands.Run(Commands.Tool("powercfg.exe"), ["/h", "on"], ct)); return "Hibernación reactivada."; }
        ),

        // === SERVICIOS EN SEGUNDO PLANO ===
        new(
            "svc-diagtrack", "Servicios en segundo plano", "Desactivar servicios de telemetría (DiagTrack)",
            "Detiene y deshabilita DiagTrack y dmwappushservice. No afecta Windows Update ni Microsoft Store.",
            true, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Services\DiagTrack", "Start") == 4,
            ct => SetServices(["DiagTrack", "dmwappushservice"], disable: true, ct),
            ct => SetServices(["DiagTrack", "dmwappushservice"], disable: false, ct)
        ),
        new(
            "svc-sysmain", "Servicios en segundo plano", "Desactivar SysMain / Superfetch",
            "Reduce lecturas/escrituras innecesarias y uso de RAM en equipos con SSD NVMe.",
            true, ["gaming"],
            () => ReadDword(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Services\SysMain", "Start") == 4,
            ct => SetServices(["SysMain"], disable: true, ct),
            ct => SetServices(["SysMain"], disable: false, ct)
        ),
        new(
            "svc-wer-maps", "Servicios en segundo plano", "Desactivar Informe de Errores y Mapas (WerSvc, MapsBroker)",
            "Deshabilita el envío de informes de fallos y la descarga en segundo plano de mapas sin conexión.",
            true, ["recommended", "gaming", "privacy"],
            () => ReadDword(RegistryHive.LocalMachine, @"SYSTEM\CurrentControlSet\Services\WerSvc", "Start") == 4,
            ct => SetServices(["WerSvc", "MapsBroker"], disable: true, ct),
            ct => SetServices(["WerSvc", "MapsBroker"], disable: false, ct)
        ),

        // === INTERFAZ Y EXPLORADOR ===
        new(
            "classic-context-menu", "Interfaz y Explorador", "Restaurar menú contextual clásico (Windows 10)",
            "Muestra todas las opciones del clic derecho directamente sin tener que pulsar «Mostrar más opciones».",
            false, ["recommended", "gaming"],
            () => { using var k = Registry.CurrentUser.OpenSubKey(@"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32"); return k != null; },
            _ =>
            {
                using var k = Registry.CurrentUser.CreateSubKey(@"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32");
                k.SetValue("", "", RegistryValueKind.String);
                return Task.FromResult("Menú contextual clásico activado (reiniciá el Explorador o cerrá sesión).");
            },
            _ =>
            {
                Registry.CurrentUser.DeleteSubKeyTree(@"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}", throwOnMissingSubKey: false);
                return Task.FromResult("Menú contextual moderno de Windows 11 restaurado.");
            }
        ),
        new(
            "end-task-taskbar", "Interfaz y Explorador", "Habilitar «Finalizar tarea» en la barra de tareas",
            "Agrega la opción rápida Finalizar tarea al hacer clic derecho sobre cualquier app en la barra de tareas.",
            false, ["recommended", "gaming"],
            () => ReadDword(RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask") == 1,
            _ => Task.FromResult(ApplyRegistryBatch("end-task-taskbar", [
                (RegistryHive.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", 1)
            ])),
            _ => Task.FromResult(RevertRegistryBatch("end-task-taskbar"))
        )
    ];

    internal static object[] CatalogStatus() => Rules.Select(r => new
    {
        r.Id, r.Group, r.Label, r.Description, r.RequiresAdmin, r.Presets,
        active = SafeCheck(r.IsActive)
    }).ToArray();

    private static bool SafeCheck(Func<bool> check)
    {
        try { return check(); }
        catch { return false; }
    }

    internal static async Task<int> Run(IEnumerable<DebloatRule> selected, bool revert, Action<string> log, CancellationToken token)
    {
        int errors = 0;
        foreach (var rule in selected)
        {
            token.ThrowIfCancellationRequested();
            if (rule.RequiresAdmin && !WindowsSetup.IsAdmin)
            {
                errors++;
                log(rule.Label + " — requiere abrir Post Formateo como administrador.");
                continue;
            }
            try
            {
                var summary = revert ? await rule.Revert(token) : await rule.Apply(token);
                log(rule.Label + " · " + summary);
            }
            catch (Exception ex) when (ex is not OperationCanceledException || !token.IsCancellationRequested)
            {
                errors++;
                log(rule.Label + " — " + ex.Message);
            }
        }
        return errors;
    }

    internal static async Task<string> CreateRestorePoint(Action<string> log, CancellationToken token)
    {
        if (!WindowsSetup.IsAdmin) throw new IOException("Crear un punto de restauración requiere permisos de administrador.");
        log("Habilitando Protección del sistema y creando punto de restauración…");
        var res = await Commands.PowerShell("""
            $sysDrive = $env:SystemDrive
            Enable-ComputerRestore -Drive "$sysDrive\" -ErrorAction SilentlyContinue
            Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore' -Name 'SystemRestorePointCreationFrequency' -Type DWord -Value 0 -ErrorAction SilentlyContinue
            Checkpoint-Computer -Description 'PostFormateo Debloat' -RestorePointType 'MODIFY_SETTINGS'
            Write-Output 'Punto de restauración creado correctamente.'
            """, token);
        var output = Commands.Require(res);
        log(output);
        return output;
    }

    private static int? ReadDword(RegistryHive hive, string subKey, string name)
    {
        using var root = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
        using var key = root.OpenSubKey(subKey);
        return key?.GetValue(name) as int?;
    }

    private static Dictionary<string, List<DebloatSavedValue>> ReadJournal() =>
        File.Exists(JournalPath) ? LocalFiles.ReadJson<Dictionary<string, List<DebloatSavedValue>>>(JournalPath) : new(LocalFiles.Paths);

    private static string ApplyRegistryBatch(string ruleId, (RegistryHive Hive, string Path, string Name, int Value)[] items)
    {
        var journal = ReadJournal();
        var saved = journal.TryGetValue(ruleId, out var existing) ? existing : [];
        foreach (var (hive, path, name, value) in items)
        {
            var fullKey = $"{hive}|{path}|{name}";
            using var root = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
            using var key = root.CreateSubKey(path);
            if (!saved.Any(s => LocalFiles.Paths.Equals(s.Key, fullKey)))
            {
                var cur = key.GetValue(name);
                saved.Add(new(fullKey, cur?.ToString(), cur == null ? "none" : key.GetValueKind(name).ToString()));
            }
            key.SetValue(name, value, RegistryValueKind.DWord);
        }
        journal[ruleId] = saved;
        LocalFiles.WriteJson(JournalPath, journal);
        return "aplicado.";
    }

    private static string RevertRegistryBatch(string ruleId)
    {
        var journal = ReadJournal();
        if (!journal.TryGetValue(ruleId, out var saved) || saved.Count == 0)
            return "sin cambio previo registrado.";
        foreach (var entry in saved)
        {
            var parts = entry.Key.Split('|');
            if (parts.Length != 3 || !Enum.TryParse<RegistryHive>(parts[0], out var hive)) continue;
            using var root = RegistryKey.OpenBaseKey(hive, RegistryView.Registry64);
            using var key = root.OpenSubKey(parts[1], writable: true);
            if (key == null) continue;
            if (entry.Kind == "none") key.DeleteValue(parts[2], throwOnMissingValue: false);
            else if (int.TryParse(entry.Value, out int num)) key.SetValue(parts[2], num, RegistryValueKind.DWord);
        }
        journal.Remove(ruleId);
        LocalFiles.WriteJson(JournalPath, journal);
        return "restaurado al valor previo.";
    }

    private static bool CheckScheduledTaskDisabled(string taskPath)
    {
        // Fast check via registry TaskCache or fallback false if unknown
        try
        {
            using var k = Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Schedule\TaskCache\Tree" + taskPath);
            if (k?.GetValue("SD") == null) return false;
            // Read state cleanly via schtasks? Avoid spawning processes during sync inventory:
            // Instead check journal if applied by PostFormateo
            var journal = ReadJournal();
            return journal.TryGetValue("telemetry-tasks", out var list) && list.Any(v => v.Value == "disabled");
        }
        catch { return false; }
    }

    private static async Task<string> SetTelemetryTasks(bool disable, CancellationToken token)
    {
        var res = await Commands.PowerShell("""
            $tasks = @(
                '\Microsoft\Windows\Application Experience\Microsoft Compatibility Appraiser',
                '\Microsoft\Windows\Application Experience\ProgramDataUpdater',
                '\Microsoft\Windows\Application Experience\StartupAppTask',
                '\Microsoft\Windows\Customer Experience Improvement Program\Consolidator',
                '\Microsoft\Windows\Customer Experience Improvement Program\UsbCeip',
                '\Microsoft\Windows\Autochk\Proxy',
                '\Microsoft\Windows\DiskDiagnostic\Microsoft-Windows-DiskDiagnosticDataCollector'
            )
            $changed = 0
            foreach ($t in $tasks) {
                $path = Split-Path $t -Parent
                if ($path -notmatch '\\$') { $path += '\' }
                $name = Split-Path $t -Leaf
                $obj = Get-ScheduledTask -TaskPath $path -TaskName $name -ErrorAction SilentlyContinue
                if ($obj) {
                    if ($env:POSTFORMATEO_DISABLE -eq '1') { Disable-ScheduledTask -InputObject $obj | Out-Null }
                    else { Enable-ScheduledTask -InputObject $obj | Out-Null }
                    $changed++
                }
            }
            Write-Output "$changed tareas actualizadas"
            """, token, new Dictionary<string, string> { ["POSTFORMATEO_DISABLE"] = disable ? "1" : "0" });
        var output = Commands.Require(res);
        var journal = ReadJournal();
        if (disable) journal["telemetry-tasks"] = [new("tasks", "disabled", "state")];
        else journal.Remove("telemetry-tasks");
        LocalFiles.WriteJson(JournalPath, journal);
        return output;
    }

    private static bool IsUltimatePowerActive()
    {
        try
        {
            using var k = Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Power\User\PowerSchemes");
            var active = k?.GetValue("ActivePowerScheme") as string;
            if (string.IsNullOrEmpty(active)) return false;
            using var scheme = k?.OpenSubKey(active);
            var friendly = scheme?.GetValue("FriendlyName") as string ?? "";
            return friendly.Contains("Ultimate", StringComparison.OrdinalIgnoreCase) || friendly.Contains("Máximo", StringComparison.OrdinalIgnoreCase);
        }
        catch { return false; }
    }

    private static async Task<string> SetPowerPlan(bool ultimate, CancellationToken token)
    {
        if (ultimate)
        {
            var res = await Commands.PowerShell("""
                $list = powercfg /list
                $match = [regex]::Match(($list -join "`n"), '([0-9a-fA-F-]{36})\s+\((?:Ultimate Performance|M[aá]ximo rendimiento)\)')
                if (-not $match.Success) {
                    $dup = powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61
                    $match = [regex]::Match(($dup -join "`n"), '([0-9a-fA-F-]{36})')
                }
                if (-not $match.Success) { throw 'No se pudo crear el plan Máximo rendimiento.' }
                powercfg /setactive $match.Groups[1].Value
                Write-Output "Plan Máximo rendimiento activado ($($match.Groups[1].Value))."
                """, token);
            return Commands.Require(res);
        }
        else
        {
            Commands.Require(await Commands.Run(Commands.Tool("powercfg.exe"), ["/setactive", "381b4222-f694-41f0-9685-ff5bb260df2e"], token));
            return "Plan de energía restaurado a Equilibrado.";
        }
    }

    private static async Task<string> SetServices(string[] services, bool disable, CancellationToken token)
    {
        var list = string.Join(",", services);
        var res = await Commands.PowerShell("""
            $names = $env:POSTFORMATEO_SVCS -split ','
            $done = @()
            foreach ($name in $names) {
                $svc = Get-Service -Name $name -ErrorAction SilentlyContinue
                if (-not $svc) { continue }
                if ($env:POSTFORMATEO_DISABLE -eq '1') {
                    Stop-Service -Name $name -Force -ErrorAction SilentlyContinue
                    Set-Service -Name $name -StartupType Disabled -ErrorAction Stop
                } else {
                    Set-Service -Name $name -StartupType Automatic -ErrorAction Stop
                    Start-Service -Name $name -ErrorAction SilentlyContinue
                }
                $done += $name
            }
            Write-Output (($done -join ', ') + $(if ($env:POSTFORMATEO_DISABLE -eq '1') { ' desactivado(s).' } else { ' restaurado(s).' }))
            """, token, new Dictionary<string, string> { ["POSTFORMATEO_SVCS"] = list, ["POSTFORMATEO_DISABLE"] = disable ? "1" : "0" });
        return Commands.Require(res);
    }
}
