export type HelpInfo = { title: string; summary: string; points?: string[]; tech?: string };
export const helpCatalog: Record<string, HelpInfo> = {
  // Perfiles de Debloat (Modo Fácil y Avanzado)
  'preset:recommended': {
    title: 'Perfil Debloat: Recomendado',
    summary: 'Equilibrio seguro para uso diario y gaming: limpia telemetría, IA molesta y publicidad sin tocar energía ni servicios que puedan necesitar algunos usuarios.',
    points: [
      'Privacidad: desactiva telemetría (AllowTelemetry=0), tareas programadas de telemetría, ID de publicidad, apps patrocinadas e historial de actividad en la nube.',
      'IA y Bloatware: desactiva Copilot, Windows Recall, Widgets/Noticias, búsqueda de Bing en Inicio y procesos en segundo plano de Edge.',
      'Gaming: desactiva Xbox Game DVR (evita caída de FPS) y activa el Modo de Juego (Game Mode).',
      'Servicios: detiene DiagTrack, WerSvc (Informe de Errores) y MapsBroker. No toca Windows Update ni Microsoft Store.',
      'Interfaz: activa el menú contextual clásico de Windows 10 y el botón «Finalizar tarea» en la barra de tareas.'
    ],
    tech: 'Incluye 16 reglas seguras. No desactiva hibernación, SysMain ni apps UWP en 2.º plano. Todo es 100 % reversible desde Ajustar Windows.'
  },
  'preset:gaming': {
    title: 'Perfil Debloat: Gaming',
    summary: 'Enfocado en bajar latencia, liberar RAM/disco y evitar procesos en segundo plano mientras jugás.',
    points: [
      'Incluye casi todo el perfil Recomendado (telemetría, Copilot, Recall, Widgets, Bing, Edge, Game DVR off, Game Mode on, DiagTrack, WerSvc, menú clásico y Finalizar tarea).',
      'Plan Máximo Rendimiento (Ultimate Performance): evita bajones de frecuencia de CPU y reduce micro-tirones.',
      'Bloquea apps UWP de Microsoft Store en segundo plano para que no consuman RAM ni CPU cuando están cerradas.',
      'Desactiva Hibernación (powercfg /h off): elimina hiberfil.sys y libera varios GB del SSD sin afectar el modo Suspensión.',
      'Desactiva SysMain (Superfetch): evita lecturas/escrituras innecesarias en SSD NVMe.'
    ],
    tech: 'Incluye 19 reglas (todas menos «Historial de actividad»). Recomendado para PCs de escritorio con SSD/NVMe. Reversible en cualquier momento.'
  },
  'preset:privacy': {
    title: 'Perfil Debloat: Privacidad',
    summary: 'Solo corta telemetría, rastreo y funciones de IA, sin cambiar el rendimiento, energía ni el aspecto visual de Windows.',
    points: [
      'Desactiva telemetría (AllowTelemetry=0), tareas programadas de diagnóstico, ID de publicidad, apps patrocinadas e historial de actividad en la nube.',
      'Desactiva Microsoft Copilot, Windows Recall, búsqueda web de Bing en Inicio y telemetría/2.º plano de Edge.',
      'Detiene los servicios DiagTrack, dmwappushservice, WerSvc y MapsBroker.',
      'NO cambia el menú clic derecho, Widgets, plan de energía, hibernación, SysMain ni ajustes de juegos.'
    ],
    tech: 'Incluye 11 reglas enfocadas 100 % en privacidad y telemetría. No afecta Windows Update ni la Microsoft Store.'
  },

  // Modo Fácil
  'easy:plan': {
    title: '¿Qué es el «Plan al USB»?',
    summary: 'Es un pequeño archivo (lapiformateo-plan.json) que se guarda junto a LapiFormateo.exe en tu pendrive para recordar cómo estaba tu PC antes de formatear.',
    points: [
      'Guarda el identificador único (MachineGuid) de tu Windows actual.',
      'Cuando terminás de reinstalar Windows y abrís LapiFormateo.exe desde el USB, compara ese ID y detecta automáticamente que el equipo es recién formateado.',
      'Guarda tu perfil de Debloat preferido, la lista de programas del catálogo que tenías instalados y la ruta de tu respaldo para ofrecerte restaurar todo en orden en el Paso 5.'
    ],
    tech: 'Archivo JSON legible sin contraseñas ni datos sensibles. No instala nada solo: después del formateo vos confirmás cada paso.'
  },
  'easy:plan-runtimes': {
    title: 'Incluir Pack Gaming en el plan',
    summary: 'Marca para instalar después de formatear todas las librerías oficiales que piden los juegos antiguos y modernos.',
    points: [
      'DirectX End-User Runtime (Junio 2010), XNA Framework 4.0 y OpenAL.',
      'Visual C++ Redistributable desde 2005 hasta 2022 (64 bits y 32 bits).',
      '.NET Desktop Runtime 8 (x64).'
    ],
    tech: 'Se descargan e instalan desde los paquetes oficiales de Microsoft vía WinGet en el Paso 5.'
  },
  'easy:plan-copy-exe': {
    title: 'Copiar LapiFormateo.exe al USB',
    summary: 'Copia una copia portable de este mismo programa al pendrive, al lado de lapiformateo-plan.json.',
    points: [
      'Así no tenés que volver a descargarlo ni buscarlo cuando arranque el Windows nuevo.',
      'Solo pesa ~5 MB y no requiere instalación.'
    ],
    tech: 'Al ejecutarlo desde el USB tras formatear, lee el plan que está en la misma carpeta.'
  },
  'easy:drivers-inf': {
    title: 'Exportar drivers ya instalados (.inf con PnPUtil)',
    summary: 'Es completamente opcional. Extrae copias .inf de los controladores de terceros que ya tenés instalados en este Windows actual.',
    points: [
      'Solo suele servir si tenés algún dispositivo raro sin drivers en internet o si vas a instalar Windows sin conexión a red.',
      'Si tenés internet o placa moderna (ej. ASUS + Windows Update), lo más limpio después de formatear es instalar drivers nuevos desde el fabricante o Windows Update en vez de arrastrar los viejos.'
    ],
    tech: 'Usa «pnputil /export-driver *». No copia software de control (como Adrenalin, NVIDIA App o Armoury Crate), solo los .inf base.'
  },

  // Opciones de USB booteable (autounattend.xml)
  'unattend:bypassRequirements': {
    title: 'Sin requisitos TPM 2.0 / CPU / RAM',
    summary: 'Agrega las claves LabConfig al instalador de Windows 11 para poder instalarlo en equipos sin chip TPM 2.0, sin Secure Boot o con procesadores no listados.',
    points: [
      'Configura BypassTPMCheck, BypassSecureBootCheck, BypassRAMCheck y BypassCPUCheck durante el arranque del instalador (WinPE).',
      'No modifica la ISO original; se aplica desde autounattend.xml.'
    ],
    tech: 'Solo aplica a instalaciones limpias de Windows 10/11 iniciando desde el USB.'
  },
  'unattend:bypassMicrosoftAccount': {
    title: 'Cuenta local (sin cuenta Microsoft)',
    summary: 'Permite crear un usuario local tradicional durante la instalación de Windows 11 sin obligarte a conectar internet ni iniciar sesión con Microsoft.',
    points: [
      'Activa BypassNRO en el primer inicio (OOBE).',
      'Muestra el botón «No tengo internet» para seguir con configuración limitada y cuenta local.'
    ],
    tech: 'Clave HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\OOBE\\BypassNRO = 1.'
  },
  'unattend:skipPrivacy': {
    title: 'Saltar pantallas de privacidad (OOBE)',
    summary: 'Omite automáticamente las preguntas iniciales de ubicación, diagnóstico, anuncios y entrada manuscrita al configurar Windows por primera vez.',
    points: [
      'Establece ProtectYourPC=3 (desactivar envío opcional) y oculta las pantallas repetitivas del asistente inicial.'
    ],
    tech: 'Directiva OOBE estándar de Microsoft en autounattend.xml.'
  },
  'unattend:disableTelemetry': {
    title: 'Sin telemetría ni anuncios desde el minuto 0',
    summary: 'Aplica políticas de privacidad automáticamente al terminar de instalar Windows, antes de que empiece a enviar datos.',
    points: [
      'Fija AllowTelemetry=0 y desactiva el ID de publicidad.',
      'Bloquea la descarga automática de apps patrocinadas (Consumer Features).',
      'Detiene los servicios DiagTrack y dmwappushservice.'
    ],
    tech: 'Se ejecuta vía script PowerShell (debloat-oobe.ps1) incluido en el USB.'
  },
  'unattend:disableAiBloat': {
    title: 'Sin Copilot, Recall ni Widgets',
    summary: 'Desactiva desde el inicio los módulos de IA y noticias que consumen memoria y recursos en Windows 11.',
    points: [
      'Deshabilita Microsoft Copilot y Windows Recall (análisis de pantalla IA).',
      'Oculta Widgets/Noticias y quita los resultados web de Bing en el menú Inicio.',
      'Desactiva el inicio rápido y segundo plano de Microsoft Edge.'
    ],
    tech: 'Se aplica por políticas oficiales del Registro (reversibles desde Ajustar Windows).'
  },
  'unattend:removeBloatApps': {
    title: 'Quitar bloatware al instalar',
    summary: 'Desinstala automáticamente aplicaciones preinstaladas innecesarias (Clipchamp, Noticias, Clima, Solitario, Bing, Office Hub, etc.) en el primer inicio.',
    points: [
      'No elimina Microsoft Store, Calculadora, Fotos ni componentes esenciales.',
      'Cualquier app eliminada se puede volver a bajar gratis desde la Microsoft Store.'
    ],
    tech: 'Ejecuta Remove-AppxPackage para el usuario al primer inicio de sesión.'
  },
  'unattend:gamingPerformance': {
    title: 'Perfil Gaming / Rendimiento en la instalación',
    summary: 'Deja Windows optimizado para juegos apenas termina de instalarse.',
    points: [
      'Activa el plan de energía Máximo Rendimiento (Ultimate Performance).',
      'Activa Modo de Juego (Game Mode) y desactiva Xbox Game DVR.',
      'Desactiva hibernación (hiberfil.sys) para ahorrar espacio en el SSD.'
    ],
    tech: 'Aplicado automáticamente en el primer arranque del sistema.'
  },
  'unattend:classicExplorer': {
    title: 'Explorador clásico al instalar',
    summary: 'Deja el Explorador de archivos listo para uso cómodo sin tener que configurarlo a mano.',
    points: [
      'Restaura el menú contextual completo de Windows 10 (sin «Mostrar más opciones»).',
      'Muestra extensiones de archivo (.exe, .zip, .dll) y activa «Finalizar tarea» en la barra de tareas.'
    ],
    tech: 'Ajustes por usuario (HKCU), totalmente reversibles.'
  },
  'unattend:copyAppToUsb': {
    title: 'Incluir LapiFormateo.exe en el USB',
    summary: 'Copia LapiFormateo.exe a la raíz del pendrive booteable para tenerlo a mano ni bien inicie el nuevo Windows.',
    points: [
      'Te permite abrir LapiFormateo desde el mismo USB de Windows para restaurar tu respaldo e instalar tus programas.'
    ],
    tech: 'No afecta el arranque UEFI ni el instalador de Windows.'
  },
  'unattend:localUser': {
    title: 'Usuario local automático (opcional)',
    summary: 'Si escribís un nombre acá, Windows crea esa cuenta local automáticamente (sin contraseña) y entra directo al escritorio sin preguntarte.',
    points: [
      'Si lo dejás vacío, el instalador te va a pedir que elijas tu nombre de usuario normalmente.',
      'Máximo 20 caracteres, sin símbolos especiales.'
    ],
    tech: 'Crea una entrada LocalAccount en el grupo Administrators dentro de autounattend.xml.'
  },

  // 20 Reglas de Debloat
  'debloat:telemetry-policy': {
    title: 'Desactivar telemetría de Windows',
    summary: 'Reduce al mínimo el envío de datos de diagnóstico a Microsoft y desactiva las ventanas emergentes que piden tu opinión sobre Windows.',
    points: [
      'Fija AllowTelemetry = 0 y DoNotShowFeedbackNotifications = 1 por política del sistema.',
      'Pone NumberOfSIUFInPeriod = 0 para no mostrar encuestas de feedback.'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection · Requiere Admin · Reversible.'
  },
  'debloat:telemetry-tasks': {
    title: 'Desactivar tareas programadas de telemetría',
    summary: 'Deshabilita tareas en segundo plano que escanean tu PC periódicamente para enviar estadísticas a Microsoft (y suelen generar picos de disco/CPU).',
    points: [
      'Desactiva: Microsoft Compatibility Appraiser (CompatTelRunner), ProgramDataUpdater, Consolidator, UsbCeip y Autochk Proxy.'
    ],
    tech: 'Programador de tareas de Windows (Disable-ScheduledTask) · Requiere Admin · Reversible.'
  },
  'debloat:advertising-id': {
    title: 'Desactivar ID de publicidad y rastreo',
    summary: 'Evita que Windows genere un identificador único para mostrarte anuncios personalizados y deje de registrar qué apps abrís desde Inicio.',
    points: [
      'Desactiva AdvertisingInfo, experiencias personalizadas con datos de diagnóstico y seguimiento de apps (Start_TrackProgs).'
    ],
    tech: 'HKCU (solo tu usuario) · No requiere Admin · Reversible.'
  },
  'debloat:consumer-features': {
    title: 'Bloquear apps patrocinadas (Consumer Features)',
    summary: 'Impide que Windows descargue e instale solo juegos promocionales o accesos directos de terceros (como Candy Crush, TikTok, Spotify promo) en el menú Inicio.',
    points: [
      'Activa DisableWindowsConsumerFeatures = 1 y DisableSoftLanding = 1.'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\CloudContent · Requiere Admin · Reversible.'
  },
  'debloat:activity-history': {
    title: 'Desactivar historial de actividad en la nube',
    summary: 'Evita que Windows guarde una línea de tiempo de tus aplicaciones/archivos abiertos y la sincronice con los servidores de Microsoft.',
    points: [
      'Desactiva EnableActivityFeed, PublishUserActivities y UploadUserActivities.'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\System · Requiere Admin · Reversible.'
  },
  'debloat:disable-copilot': {
    title: 'Desactivar Microsoft Copilot',
    summary: 'Deshabilita el asistente de IA Copilot integrado en Windows y oculta su panel lateral.',
    points: [
      'Aplica TurnOffWindowsCopilot = 1 tanto a nivel de equipo (HKLM) como de usuario (HKCU).'
    ],
    tech: 'Política oficial de WindowsCopilot · Requiere Admin · Reversible.'
  },
  'debloat:disable-recall': {
    title: 'Desactivar Windows Recall (capturas IA)',
    summary: 'Bloquea la función de Windows 11 24H2+ que toma capturas de pantalla periódicas para analizarlas con IA.',
    points: [
      'Fija DisableAIDataAnalysis = 1 y AllowRecallEnablement = 0.'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\WindowsAI · Requiere Admin · Reversible.'
  },
  'debloat:disable-widgets': {
    title: 'Desactivar Widgets y Noticias',
    summary: 'Elimina el panel de Widgets, clima y feed de noticias de MSN de la barra de tareas, ahorrando RAM y procesos de WebView2 en segundo plano.',
    points: [
      'Fija AllowNewsAndInterests = 0 por política del sistema.'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Dsh · Requiere Admin · Reversible.'
  },
  'debloat:disable-bing-search': {
    title: 'Quitar búsqueda web de Bing en Inicio',
    summary: 'Hace que el buscador del menú Inicio busque únicamente tus programas, archivos y ajustes locales, mucho más rápido y sin resultados web de Bing.',
    points: [
      'Configura DisableSearchBoxSuggestions = 1 y BingSearchEnabled = 0.'
    ],
    tech: 'HKCU (solo tu usuario) · No requiere Admin · Reversible.'
  },
  'debloat:edge-debloat': {
    title: 'Optimizar Edge (sin 2.º plano ni telemetría)',
    summary: 'Evita que Microsoft Edge se abra solo al prender la PC o quede consumiendo RAM cerrado, y quita su barra lateral y asistente de compras.',
    points: [
      'Desactiva StartupBoostEnabled, BackgroundModeEnabled, HubsSidebarEnabled, EdgeShoppingAssistantEnabled y DiagnosticData.'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge · Requiere Admin · Reversible.'
  },
  'debloat:ultimate-power': {
    title: 'Activar plan Máximo Rendimiento',
    summary: 'Desbloquea y activa el plan oculto «Ultimate Performance» de Windows para minimizar la latencia de cambio de frecuencia de CPU.',
    points: [
      'Reduce micro-tirones en juegos competitivos y tareas pesadas.',
      'En notebooks puede aumentar el consumo de batería; al revertir vuelve a «Equilibrado».'
    ],
    tech: 'powercfg -duplicatescheme e9a42b02-d5df-448d-aa00-03f14749eb61 · Requiere Admin · Reversible.'
  },
  'debloat:game-dvr-full': {
    title: 'Desactivar Xbox Game DVR (sistema)',
    summary: 'Desactiva la grabación de pantalla continua en segundo plano de Xbox Game Bar, conocida por bajar FPS y agregar input lag en muchos juegos.',
    points: [
      'Fija AllowGameDVR = 0 y GameDVR_Enabled = 0.',
      'No afecta OBS, NVIDIA ShadowPlay ni AMD ReLive.'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\GameDVR · Requiere Admin · Reversible.'
  },
  'debloat:game-mode': {
    title: 'Activar Modo de Juego (Game Mode)',
    summary: 'Le indica a Windows que priorice CPU/GPU al juego activo y pause actualizaciones o notificaciones mientras jugás.',
    points: [
      'Activa AutoGameModeEnabled = 1 y AllowAutoGameMode = 1.'
    ],
    tech: 'HKCU\\SOFTWARE\\Microsoft\\GameBar · No requiere Admin · Reversible.'
  },
  'debloat:background-apps': {
    title: 'Bloquear apps UWP en segundo plano',
    summary: 'Impide que aplicaciones de la Microsoft Store sigan corriendo en segundo plano cuando las cerrás, ahorrando memoria RAM y ciclos de CPU.',
    points: [
      'Fija LetAppsRunInBackground = 2 (Forzar denegación) y GlobalUserDisabled = 1.',
      'No afecta programas de escritorio normales (Discord, Steam, OBS, etc.).'
    ],
    tech: 'HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\AppPrivacy · Requiere Admin · Reversible.'
  },
  'debloat:disable-hibernation': {
    title: 'Desactivar hibernación (libera SSD)',
    summary: 'Desactiva el modo Hibernación y borra el archivo oculto C:\\hiberfil.sys, liberando entre 6 GB y 25 GB de espacio en tu SSD.',
    points: [
      'El modo «Suspender» (Sleep) sigue funcionando con normalidad.',
      'Al desactivar hibernación también se desactiva el Inicio Rápido (Fast Startup), lo que evita bugs de drivers al reiniciar.'
    ],
    tech: 'powercfg /h off · Requiere Admin · Reversible con powercfg /h on.'
  },
  'debloat:svc-diagtrack': {
    title: 'Desactivar servicio de telemetría (DiagTrack)',
    summary: 'Detiene y deshabilita el servicio principal de telemetría de Windows (Experiencias del usuario y telemetría asociadas).',
    points: [
      'Deshabilita DiagTrack y dmwappushservice.',
      'No rompe Windows Update, Microsoft Store ni Xbox.'
    ],
    tech: 'Servicios de Windows (StartupType = Disabled) · Requiere Admin · Reversible.'
  },
  'debloat:svc-sysmain': {
    title: 'Desactivar SysMain / Superfetch',
    summary: 'Detiene el servicio que precarga programas en RAM constantemente. Útil en discos mecánicos viejos, pero innecesario en SSDs NVMe rápidos.',
    points: [
      'Reduce escrituras/lecturas aleatorias en segundo plano en tu SSD y evita picos del 100 % de uso de disco.'
    ],
    tech: 'Servicio SysMain (StartupType = Disabled) · Requiere Admin · Reversible.'
  },
  'debloat:svc-wer-maps': {
    title: 'Desactivar Informe de Errores y Mapas',
    summary: 'Deshabilita dos servicios en segundo plano que casi nadie usa: el envío de reportes de fallos a Microsoft y el descargador automático de mapas offline.',
    points: [
      'Deshabilita WerSvc (Windows Error Reporting) y MapsBroker.'
    ],
    tech: 'Servicios de Windows · Requiere Admin · Reversible.'
  },
  'debloat:classic-context-menu': {
    title: 'Menú contextual clásico (Windows 10)',
    summary: 'Recupera el menú completo al hacer clic derecho sobre archivos y carpetas en Windows 11, evitando tener que tocar «Mostrar más opciones» cada vez.',
    points: [
      'Muestra directamente opciones de 7-Zip, WinRAR, VS Code, Git, etc.',
      'Se refleja al reiniciar el Explorador o cerrar sesión.'
    ],
    tech: 'HKCU\\Software\\Classes\\CLSID\\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2} · Reversible.'
  },
  'debloat:end-task-taskbar': {
    title: 'Habilitar «Finalizar tarea» en la barra',
    summary: 'Agrega la opción directa «Finalizar tarea» cuando hacés clic derecho en cualquier app de la barra de tareas, sin tener que abrir el Administrador de tareas.',
    points: [
      'Ideal para cerrar rápido un juego o programa colgado.'
    ],
    tech: 'TaskbarEndTask = 1 (función nativa de Windows 11) · No requiere Admin · Reversible.'
  },

  // 6 Preferencias de usuario (User Tweaks)
  'tweak:HideFileExt': {
    title: 'Mostrar extensiones de archivo',
    summary: 'Hace visible la extensión real de todos los archivos (.exe, .zip, .png, .pdf) en el Explorador de Windows.',
    points: [
      'Evita confusiones y ayuda a detectar archivos sospechosos (ej. factura.pdf.exe).'
    ],
    tech: 'HKCU\\...\\Explorer\\Advanced\\HideFileExt = 0 · Reversible.'
  },
  'tweak:Hidden': {
    title: 'Mostrar archivos ocultos',
    summary: 'Muestra carpetas y archivos ocultos como AppData, .git o configuraciones locales en el Explorador.',
    points: [
      'No muestra archivos críticos protegidos del sistema operativo.'
    ],
    tech: 'HKCU\\...\\Explorer\\Advanced\\Hidden = 1 · Reversible.'
  },
  'tweak:ShowSyncProviderNotifications': {
    title: 'Ocultar avisos de sincronización',
    summary: 'Elimina los banners publicitarios de OneDrive y espacio en la nube que aparecen arriba dentro del Explorador de archivos.',
    points: [
      'No desinstala ni desconecta OneDrive si lo usás; solo oculta los avisos molestos.'
    ],
    tech: 'HKCU\\...\\Explorer\\Advanced\\ShowSyncProviderNotifications = 0 · Reversible.'
  },
  'tweak:SubscribedContent-338389Enabled': {
    title: 'Quitar sugerencias de Windows',
    summary: 'Desactiva los consejos, trucos y notificaciones promocionales de funciones de Microsoft en Windows.',
    points: [
      'Reduce interrupciones en el centro de notificaciones y pantalla de bloqueo.'
    ],
    tech: 'ContentDeliveryManager\\SubscribedContent-338389Enabled = 0 · Reversible.'
  },
  'tweak:SubscribedContent-310093Enabled': {
    title: 'Quitar pantalla de bienvenida',
    summary: 'Evita que después de cada actualización mensual de Windows te aparezca la pantalla azul a pantalla completa pidiendo configurar OneDrive, Edge o Microsoft 365.',
    points: [
      'Te deja entrar directo a tu escritorio tras reiniciar por Windows Update.'
    ],
    tech: 'ContentDeliveryManager\\SubscribedContent-310093Enabled = 0 · Reversible.'
  },
  'tweak:HistoricalCaptureEnabled': {
    title: 'Desactivar captura en 2.º plano',
    summary: 'Desactiva la grabación continua de los últimos segundos de juego por parte de Game DVR en tu cuenta de usuario.',
    points: [
      'Libera uso constante de codificador de video de tu GPU y escrituras en disco.'
    ],
    tech: 'HKCU\\...\\GameDVR\\HistoricalCaptureEnabled = 0 · Reversible.'
  },

  // Otras opciones y botones clave
  'backup:diagnosis': {
    title: 'Diagnóstico pre-formateo de tus carpetas',
    summary: 'LapiFormateo revisa en qué disco vive cada carpeta personal de Windows (Escritorio, Documentos, Descargas, Imágenes, Música y Vídeos) antes de respaldar.',
    points: [
      'Si una carpeta ya está en otro disco físico (ej. D:\\ o E:\\), NO se borra al formatear C:\\: podés dejarla sin marcar para ahorrar tiempo y espacio.',
      'Si algunas carpetas siguen en C:\\ (o están todas en C:\\), conviene marcarlas o usar el preset «Todo lo de C:\\» para no perder nada.',
      'Si tenés tus carpetas en otro disco, podés usar ese mismo disco con un clic para guardar el respaldo de tus programas y configuraciones.'
    ],
    tech: 'También guardamos este mapa de carpetas en lapiformateo-plan.json para recordar tus ubicaciones después de formatear.'
  },
  'backup:preset-safe': {
    title: 'Selección rápida: Todo lo de C:\\ (inteligente)',
    summary: 'Marca automáticamente todas las aplicaciones, configuraciones y carpetas detectadas que están en el disco del sistema (C:\\) y omite las que ya están a salvo en otro disco.',
    points: [
      'Incluye navegadores, chats IA, desarrollo/SSH, periféricos, OBS, 3D, audio y solo las carpetas personales que todavía viven en C:\\.',
      'Evita duplicar carpetas enormes (como Vídeos o Descargas) que ya moviste a otro disco.'
    ],
    tech: 'Podés ajustar manualmente cualquier casilla después de aplicar el preset.'
  },
  'backup:show-missing': {
    title: 'Ver rutas sin datos',
    summary: 'Muestra también las aplicaciones soportadas por LapiFormateo que actualmente no tienen archivos en tu PC.',
    points: [
      'Útil para comprobar qué rutas escanea la app o ver si algún programa guarda sus datos en otra carpeta personalizada.'
    ],
    tech: 'Las rutas sin datos aparecen deshabilitadas para selección.'
  },
  'restore:replace': {
    title: 'Reemplazar archivos distintos (.bak)',
    summary: 'Controla qué pasa si al restaurar ya existe un archivo con el mismo nombre pero distinto contenido en tu PC nueva.',
    points: [
      'Desmarcado (más seguro): conserva los archivos que ya existen y solo copia los faltantes.',
      'Marcado: reemplaza el archivo con el de tu respaldo y renombra el archivo previo con extensión .bak para no perderlo.'
    ],
    tech: 'Los archivos idénticos (mismo SHA-256) siempre se omiten automáticamente.'
  },
  'apps:netfx3': {
    title: 'Habilitar .NET Framework 3.5',
    summary: 'Activa la característica opcional de Windows que incluye .NET Framework 2.0, 3.0 y 3.5.',
    points: [
      'Es indispensable para muchos juegos de 2006–2014 y utilidades clásicas de Windows.',
      'Se instala directo desde Windows Update mediante DISM sin bajar instaladores de terceros.'
    ],
    tech: 'dism /online /enable-feature /featurename:NetFX3 /all · Requiere Admin.'
  },
  'apps:cleanTemp': {
    title: 'Limpiar temporales y caché de shaders',
    summary: 'Libera espacio borrando archivos temporales de Windows y cachés de shaders viejos que ya no están en uso.',
    points: [
      'Limpia %TEMP%, C:\\Windows\\Temp y cachés de shaders de DirectX / NVIDIA (DXCache, GLCache).',
      'Nunca borra documentos personales, partidas guardadas ni programas instalados.'
    ],
    tech: 'Los archivos bloqueados por programas abiertos se omiten automáticamente sin error.'
  },
  'apps:preset-gaming': {
    title: 'Pack Gaming completo',
    summary: 'Selecciona de una vez todas las librerías que evitan errores tipo «Falta VCRUNTIME140.dll» o «d3dx9_43.dll» al abrir juegos.',
    points: [
      'DirectX End-User Runtime (2010), XNA 4.0 y OpenAL.',
      'Visual C++ Redistributable 2005, 2008, 2010, 2012, 2013 y 2015–2022 (x64 y x86).',
      '.NET Desktop Runtime 8 (x64).'
    ],
    tech: 'Todos son instaladores oficiales de Microsoft descargados vía WinGet.'
  },
  'drivers:offline-export': {
    title: 'Exportar controladores (.inf con PnPUtil)',
    summary: 'Copia los archivos .inf de drivers de terceros actualmente instalados en Windows hacia una carpeta de respaldo.',
    points: [
      'Es opcional: si después de formatear tenés internet, normalmente conviene bajar drivers nuevos desde el fabricante o Windows Update.',
      'Sirve como red de seguridad si tenés hardware viejo o adaptadores Wi-Fi/Red que Windows no reconoce sin internet.'
    ],
    tech: 'pnputil.exe /export-driver * <carpeta> · Requiere Admin.'
  }
};

export function resolveHelp(key: string, fallbackTitle = '', fallbackDesc = ''): HelpInfo {
  if (helpCatalog[key]) return helpCatalog[key];
  if (key.startsWith('runtime:')) {
    const id = key.slice('runtime:'.length);
    return {
      title: fallbackTitle || id,
      summary: fallbackDesc || 'Librería oficial redistribuible necesaria para ejecutar juegos y aplicaciones de Windows.',
      points: [
        'Se descarga e instala de forma silenciosa desde el repositorio oficial de WinGet.',
        'Es seguro tener varias versiones de Visual C++ o .NET instaladas al mismo tiempo: los juegos usan la versión exacta con la que fueron compilados.'
      ],
      tech: 'Paquete WinGet oficial: ' + id
    };
  }
  return {
    title: fallbackTitle || 'Detalle de la opción',
    summary: fallbackDesc || 'Esta opción configura el comportamiento indicado de forma segura.',
    points: [],
    tech: ''
  };
}
