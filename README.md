# LapiFormateo

Utilidad portable con motor **100% en Rust** (`tao` + `wry`, ~6 MB, sin .NET) para Windows x64, pensada para preparar un formateo y dejar el equipo listo al reinstalar, con actualizaciones automáticas integradas desde GitHub Releases.

![Modo Fácil de LapiFormateo](docs/screenshot-easy.png)

![Datos de esta PC: qué se borra y qué no](docs/screenshot-sheet.png)

![Modo Avanzado de LapiFormateo](docs/screenshot.png)

## Descarga

Descargá la última versión estable de `LapiFormateo.exe` desde la sección **Releases** de este repositorio y ejecutalo desde la unidad donde quieras conservarlo.

## Funciones principales

### Antes de formatear
- **Datos de esta PC**: lee discos y particiones y marca cuáles se borran y cuáles no. Avisa de BitLocker, de discos iguales y de lo que falte para Windows 11. La lista queda en el pendrive y en un QR de texto que se lee sin internet.
- **Modo automático**: arma el pendrive, hace el respaldo y guarda el plan de corrido. No borra Windows: eso se hace en el instalador.
- **Equipo y cuenta**: saltea los requisitos de Windows 11 solo si la PC no cumple o si el pendrive es para otra, y deja elegir entre cuenta local y cuenta de Microsoft.
- **Crear respaldo con verificación SHA-256**: detecta automáticamente más de 70 rutas locales de chats de IA local (LM Studio, Jan, GPT4All, Ollama, Chatbox, AnythingLLM, Open WebUI, Codex, Claude), navegadores (Chrome, Edge, Brave, Vivaldi, Firefox), editores (VS Code, Antigravity, Notepad++, Obsidian), streaming y diseño (OBS Studio, Streamlabs, Adobe), impresión 3D (Bambu Studio, OrcaSlicer, Cura, PrusaSlicer), música y audio (FL Studio, Ableton, REAPER, Audacity, Voicemeeter, Equalizer APO, NVIDIA Broadcast, Wave Link, FxSound), juegos de ritmo (Clone Hero, osu!, YARG), periféricos y RGB (HYTE Nexus, Logitech G HUB, Logi Options+, Corsair iCUE, Razer Synapse, HyperX NGENUITY, SteelSeries GG/Sonar, Elgato Stream Deck, OpenRGB) y carpetas personales, además de carpetas o archivos personalizados.
- **USB booteable (Windows 95 → 11 + Linux y Retro Gaming)**:
  - **Windows 10 / 11 + Debloat automático**: genera `autounattend.xml` y scripts de debloat integrados en el pendrive (omitir TPM/Secure Boot/RAM, cuenta local con `BypassNRO`, privacidad OOBE, desactivar telemetría/Copilot/Recall/Widgets, quitar bloatware y perfil Gaming), con soporte UEFI + Secure Boot (`DISM /Split-Image` automático si `install.wim` supera 4 GB) o exportación directa de `autounattend.xml` sin formatear.
  - **Versiones anteriores de Windows**: accesos directos con selector de arquitectura 32/64 bits (Windows 8.1, 8, 7 SP1, Vista, XP SP3, 98 SE y 95).
  - **Linux y Retro Gaming**: grabación directa en modo bloque (DD) para `.iso`, `.img` y `.img.gz` (descompresión al vuelo) con enlaces oficiales a Ubuntu, Linux Mint, CachyOS, Debian, CentOS Stream, Pop!_OS, Fedora, Arch Linux, Batocera.linux y Recalbox.
- **Exportar controladores sin conexión**: respalda el almacén de drivers de terceros mediante `PnPUtil`.

### Después de formatear
- **Windows 10 con actualizaciones hasta octubre de 2027**: prepara Windows Update para inscribirse en el programa oficial de Microsoft (ESU).
- **Restaurar y verificar respaldo**: lee `respaldo.json`, valida cada archivo por SHA-256 y restaura conservando archivos existentes o creando copias `.bak` si elegís reemplazar.
- **Carpetas de usuario**: reubica Escritorio, Descargas, Documentos, Imágenes, Música y Vídeos a otra unidad fija verificando la copia antes de aplicar cambios, con opción de revertir.
- **Controladores**: catálogo integrado para ASUS TUF GAMING X870-PLUS WIFI, búsqueda por hardware en Windows Update e instalación de drivers INF exportados.
- **Programas, Librerías y Desinstalador**:
  - **Catálogo de 167 programas** (WinGet, GitHub con verificación SHA-256, Microsoft Store, sitios oficiales, FormAI Suite, [LapiProgramas](https://lapiprogramas.jokerlan.xyz) y 48 apps web de [Everything](https://github.com/HeyPuter/everything)): Steam, Epic Games, League of Legends, Discord, MSI Afterburner, RivaTuner, OBS, navegadores, herramientas de IA, desarrollo (VS Code, DBeaver, Bruno, Postman, WinSCP, WireGuard), impresión 3D, periféricos (HYTE Nexus, G HUB, iCUE, SteelSeries GG, Stream Deck) y más.
  - **Librerías y Runtimes para juegos**: instalación en 1 clic de DirectX End-User Runtime (DX9/10/11), Visual C++ Redistributable 2005–2022 (x64 y x86), .NET Desktop Runtime 6/8/9, .NET Framework 3.5, XNA 4.0 y OpenAL.
  - **Desinstalador y Cleaner**: listado de programas instalados con desinstalación oficial y limpieza segura de temporales (`%TEMP%` y cachés de shaders).
- **Ajustar y debloatear Windows**: 20 reglas seguras y reversibles (telemetría, tareas programadas, Copilot, Recall, Widgets, Bing, Edge, Máximo Rendimiento, Game DVR, servicios no esenciales, menú contextual clásico), perfiles rápidos (*Recomendado*, *Gaming*, *Privacidad*), creación de punto de restauración y desinstalación de 24 apps preinstaladas opcionales.

## Compilar desde el código fuente

Requisitos: [Rust](https://www.rust-lang.org/tools/install) (toolchain MSVC en Windows x64).

```powershell
cargo build --release
```

La interfaz está hecha con React y Tailwind en `web/`. El resultado ya viene en `ui`, así que Node solo hace falta para cambiarla: `npm install` y `npm run build` dentro de `web/`, y después `cargo build`.

El ejecutable portable nativo se genera en `target\release\LapiFormateo.exe`.
