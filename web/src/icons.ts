import { Bluetooth, Cpu, EthernetPort, Monitor, Usb, Volume2, Wifi, type LucideIcon } from "lucide-react";

export const programs: Record<string, string> = {
  'TechPowerUp.NVCleanstall': 'nvcleanstall',
  'Guru3D.Afterburner': 'app-afterburner',
  'Guru3D.RTSS': 'svg:rtss',
  'shanselman/gputaskman': 'gputaskman',
  'VideoLAN.VLC': 'vlc',
  '9PFHDD62MXS1': 'app-applemusic',
  'RARLab.WinRAR': 'winrar',
  'AppWork.JDownloader': 'app-jdownloader',
  'DelugeTeam.Deluge': 'app-deluge',
  'DBeaver.DBeaver.Community': 'app-dbeaver',
  'Overwolf.CurseForge': 'app-curseforge',
  'Bruno.Bruno': 'app-bruno',
  'Postman.Postman': 'svg:postman',
  'WinSCP.WinSCP': 'svg:winscp',
  'WireGuard.WireGuard': 'app-wireguard',
  'Anthropic.Claude': 'claude',
  'OpenAI.Codex': 'codex',
  'OpenAI.ChatGPT': 'chatgpt',
  'Google.Antigravity': 'antigravity',
  'ElementLabs.LMStudio': 'lmstudio',
  'Jan.Jan': 'jan',
  'nomic.gpt4all': 'gpt4all',
  'Ollama.Ollama': 'ollama',
  'Bin-Huang.Chatbox': 'chatbox',
  'Google.Chrome': 'chrome',
  'Brave.Brave': 'brave',
  'Vivaldi.Vivaldi': 'vivaldi',
  'Mozilla.Firefox': 'firefox',
  'OBSProject.OBSStudio': 'app-obs',
  'Streamlabs.Streamlabs': 'svg:streamlabs',
  'Adobe.CreativeCloud': 'svg:adobe',
  'Bambulab.Bambustudio': 'app-bambu',
  'SoftFever.OrcaSlicer': 'svg:slicer',
  'Ultimaker.Cura': 'app-cura',
  'Prusa3D.PrusaSlicer': 'svg:prusa',
  'Cockos.REAPER': 'svg:music',
  'Audacity.Audacity': 'svg:audacity',
  'VB-Audio.Voicemeeter': 'svg:music',
  'Notepad++.Notepad++': 'notepadpp',
  'mRemoteNG.mRemoteNG': 'mremoteng',
  'Obsidian.Obsidian': 'obsidian',
  'awawa-dev/HyperHDR': 'hyperhdr',
  'hyte-nexus': 'app-hyte',
  'Logitech.GHUB': 'app-logitech',
  'Logitech.OptionsPlus': 'svg:logitech',
  'Corsair.iCUE.5': 'app-corsair',
  'SteelSeries.GG': 'svg:steelseries',
  'Elgato.StreamDeck': 'svg:elgato',
  'Elgato.WaveLink': 'svg:elgato',
  'OpenRGB.OpenRGB': 'svg:rgb',
  'FxSound.FxSound': 'svg:mixer',
  'crmne/spotifast': 'spotifast',
  'gelenmedya/rustyfiles': 'rustyfiles',
  capy: 'capy',
  root: 'root',
  'Discord.Discord': 'app-discord',
  'grapedjuice/ytm-rs': 'ytm-rs',
  'Microsoft.VisualStudioCode': 'vscode',
  'Valve.Steam': 'steam',
  'EpicGames.EpicGamesLauncher': 'app-epic',
  'RiotGames.LeagueOfLegends.LA2': 'svg:lol',
  'CloneHeroTeam.CloneHero': 'app-clonehero',
  'ppy.osu': 'svg:osu',
  'Mobatek.MobaXterm': 'mobaxterm'
};

/** Logo de un programa del catálogo. Los LapiProgramas y las apps web llevan el nombre de su archivo en el id. */
export const programIcon = (id: string): string | undefined => programs[id] ?? (id.startsWith('web:') ? id.replace(':', '-') : id.startsWith('GonzaCass/') ? id.slice(10).toLowerCase() : undefined);

export const backupIcons: Record<string, string> = {
  lmstudio: 'lmstudio', 'lmstudio-legacy': 'lmstudio', 'lmstudio-presets': 'lmstudio',
  'jan-roaming': 'jan', 'jan-user': 'jan', gpt4all: 'gpt4all', 'gpt4all-settings': 'gpt4all',
  'ollama-history': 'ollama', chatbox: 'chatbox', anythingllm: 'anythingllm', openwebui: 'open-webui',
  codex: 'codex', claude: 'claude', 'claude-settings': 'claude', 'claude-desktop': 'claude',
  vscode: 'vscode', antigravity: 'antigravity', chrome: 'chrome', edge: 'edge', brave: 'brave',
  vivaldi: 'vivaldi', firefox: 'firefox', hyperhdr: 'hyperhdr', 'hyperhdr-legacy': 'hyperhdr',
  notepadpp: 'notepadpp', mremoteng: 'mremoteng', mobaxterm: 'mobaxterm', 'mobaxterm-docs': 'mobaxterm',
  obsidian: 'obsidian', vlc: 'vlc',
  obs: 'app-obs', streamlabs: 'svg:streamlabs', 'adobe-roaming': 'svg:adobe', 'adobe-docs': 'svg:adobe',
  bambustudio: 'app-bambu', orcaslicer: 'svg:slicer', cura: 'app-cura', prusaslicer: 'svg:prusa',
  flstudio: 'svg:music', ableton: 'svg:music', 'ableton-lib': 'svg:music', reaper: 'svg:music',
  audacity: 'svg:audacity', voicemeeter: 'svg:music',
  'clonehero-docs': 'app-clonehero', 'clonehero-local': 'app-clonehero', osu: 'svg:osu', 'osu-lazer': 'svg:osu', yarg: 'svg:clonehero',
  'voicemeeter-xml': 'svg:mixer', 'equalizer-apo': 'svg:mixer', 'nvidia-broadcast': 'nvidia',
  'elgato-wavelink': 'svg:elgato', fxsound: 'svg:mixer', krisp: 'svg:mixer',
  'hyte-nexus': 'app-hyte', 'logitech-ghub': 'app-logitech', 'logi-options': 'svg:logitech',
  'corsair-icue5': 'app-corsair', 'corsair-icue4': 'app-corsair', 'razer-synapse': 'svg:razer',
  'hyperx-ngenuity': 'svg:hyperx', 'steelseries-gg': 'svg:steelseries',
  'elgato-streamdeck': 'svg:elgato', openrgb: 'svg:rgb'
};

export const windowsApps: Record<string, string> = {
  'Clipchamp.Clipchamp': 'clipchamp',
  'Microsoft.BingNews': 'news',
  'Microsoft.BingWeather': 'weather',
  'Microsoft.MicrosoftSolitaireCollection': 'solitaire',
  'Microsoft.WindowsFeedbackHub': 'feedback',
  'Microsoft.Todos': 'todo',
  'Microsoft.OutlookForWindows': 'outlook',
  'Microsoft.GamingApp': 'xbox',
  'Microsoft.XboxGamingOverlay': 'gamebar',
  'Microsoft.YourPhone': 'phonelink',
  'Microsoft.WindowsMaps': 'maps',
  'Microsoft.WindowsSoundRecorder': 'recorder'
};

const vendors: [RegExp, string][] = [
  [/\bnvidia\b|\bgeforce\b|\bquadro\b/i, 'nvidia'],
  [/\bamd\b|advanced micro devices|radeon|ryzen/i, 'amd'],
  [/\bintel\b/i, 'intel'],
  [/\basus\b|asustek/i, 'asus'],
  [/\bacer\b/i, 'acer'],
  [/\brealtek\b/i, 'realtek'],
  [/\bmediatek\b|media tek/i, 'mediatek'],
  [/\bqualcomm\b/i, 'qualcomm'],
  [/\bbroadcom\b/i, 'broadcom'],
  [/\bdts\b|dtsinc/i, 'dts'],
  [/\bite\b/i, 'ite'],
  [/\bmicrosoft\b/i, 'microsoft'],
  [/\bwindows\b/i, 'windows']
];

export const vendorIcon = (value?: string | null) => vendors.find(([pattern]) => pattern.test(value || ''))?.[1];

const types: [RegExp, LucideIcon][] = [
  [/bluetooth/i, Bluetooth],
  [/wireless|wi[\s-]?fi|wlan/i, Wifi],
  [/\blan\b|ethernet|\bnet\b|\bnetwork\b|rndis/i, EthernetPort],
  [/audio|sound|\bmedia\b|speaker/i, Volume2],
  [/display|video|\bvga\b|graphics/i, Monitor],
  [/\busb\b|ucm|extension/i, Usb]
];

export const driverGlyph = (value?: string | null) => types.find(([pattern]) => pattern.test(value || ''))?.[1] || Cpu;

const svg = (inner: string) => '<svg class="os-svg" viewBox="0 0 32 32" width="100%" height="100%" aria-hidden="true">' + inner + '</svg>';

export const osIcons: Record<string, string> = {
  // Windows 11 — 4 modern blue gradient-toned squares
  win11: svg('<rect x="4" y="4" width="11" height="11" rx="1.5" fill="#4cc2ff"/><rect x="17" y="4" width="11" height="11" rx="1.5" fill="#28a8ea"/><rect x="4" y="17" width="11" height="11" rx="1.5" fill="#0078d4"/><rect x="17" y="17" width="11" height="11" rx="1.5" fill="#005fb8"/>'),
  // Windows 10 — perspective 4-pane cyan/blue
  win10: svg('<path d="M4 7.5 14.8 6v9.2H4V7.5zm12.4-1.7L28 4v11.2H16.4V5.8zM4 16.8h10.8V26L4 24.5v-7.7zm12.4 0H28V28l-11.6-1.8v-9.4z" fill="#00adef"/>'),
  // Windows 8.1 — deep teal-blue perspective panes
  win81: svg('<path d="M4 7.5 14.8 6v9.2H4V7.5zm12.4-1.7L28 4v11.2H16.4V5.8zM4 16.8h10.8V26L4 24.5v-7.7zm12.4 0H28V28l-11.6-1.8v-9.4z" fill="#68217a"/>'),
  // Windows 8 — classic Metro cyan
  win8: svg('<path d="M4 7.5 14.8 6v9.2H4V7.5zm12.4-1.7L28 4v11.2H16.4V5.8zM4 16.8h10.8V26L4 24.5v-7.7zm12.4 0H28V28l-11.6-1.8v-9.4z" fill="#00bcf2"/>'),
  // Windows 7 — iconic 4-color waving flag
  win7: svg('<path d="M5 7c3.5-1.5 6.8-1 9.8.5l-1.5 7.4C10.5 13.5 7.2 13 3.7 14.5L5 7z" fill="#f25022"/><path d="M16.5 8.1c3.2 1.3 6.3 1.7 9.8.2l-1.5 7.4c-3.4 1.5-6.6 1.1-9.8-.2l1.5-7.4z" fill="#7fba00"/><path d="M3.3 16.3c3.5-1.5 6.8-1 9.8.5l-1.5 7.4c-3-1.5-6.3-2-9.8-.5l1.5-7.4z" fill="#00a4ef"/><path d="M14.8 17.4c3.2 1.3 6.3 1.7 9.8.2l-1.5 7.4c-3.4 1.5-6.6 1.1-9.8-.2l1.5-7.4z" fill="#ffb900"/>'),
  // Windows Vista — glowing orb + 4-color panes
  winvista: svg('<circle cx="16" cy="16" r="13" fill="#0b3b68" stroke="#4cc2ff" stroke-width="1.6"/><path d="M8.5 10c2.2-.9 4.3-.6 6.2.3l-.9 4.7c-1.9-.9-4-1.2-6.2-.3l.9-4.7z" fill="#f25022"/><path d="M16.1 10.8c2 .8 4 1.1 6.2.2l-.9 4.7c-2.2.9-4.2.6-6.2-.2l.9-4.7z" fill="#7fba00"/><path d="M7.3 16.2c2.2-.9 4.3-.6 6.2.3l-.9 4.7c-1.9-.9-4-1.2-6.2-.3l.9-4.7z" fill="#00a4ef"/><path d="M14.9 17c2 .8 4 1.1 6.2.2l-.9 4.7c-2.2.9-4.2.6-6.2-.2l.9-4.7z" fill="#ffb900"/>'),
  // Windows XP — classic bright 4-color flag
  winxp: svg('<path d="M6 6.5c3.2-1.4 6.2-.9 9 .5l-1.4 7.2c-2.8-1.4-5.8-1.9-9-.5L6 6.5z" fill="#ea3e23"/><path d="M16.8 7.8c3 1.2 6 1.6 9.2.2l-1.4 7.2c-3.2 1.4-6.2 1-9.2-.2l1.4-7.2z" fill="#7cbb00"/><path d="M4.2 15.8c3.2-1.4 6.2-.9 9 .5l-1.4 7.2c-2.8-1.4-5.8-1.9-9-.5l1.4-7.2z" fill="#00a1f1"/><path d="M15 17.1c3 1.2 6 1.6 9.2.2l-1.4 7.2c-3.2 1.4-6.2 1-9.2-.2l1.4-7.2z" fill="#ffbb00"/>'),
  // Windows 98 — retro pixelated flag trail + 4 panes
  win98: svg('<rect x="3" y="9" width="2.5" height="2.5" fill="#9ca3af"/><rect x="3" y="14" width="2.5" height="2.5" fill="#9ca3af"/><rect x="6.5" y="11" width="2.5" height="2.5" fill="#cbd5e1"/><path d="M11 7.5h7v7h-7z" fill="#ef4444"/><path d="M19.5 7.5h7v7h-7z" fill="#22c55e"/><path d="M11 16h7v7h-7z" fill="#3b82f6"/><path d="M19.5 16h7v7h-7z" fill="#facc15"/>'),
  // Windows 95 — classic Win95 teal + 4 retro panes
  win95: svg('<rect x="3" y="3" width="26" height="26" rx="4" fill="#008080"/><rect x="7.5" y="7.5" width="7.5" height="7.5" fill="#ef4444"/><rect x="17" y="7.5" width="7.5" height="7.5" fill="#22c55e"/><rect x="7.5" y="17" width="7.5" height="7.5" fill="#38bdf8"/><rect x="17" y="17" width="7.5" height="7.5" fill="#facc15"/>'),

  // Linux & Retro Gaming
  ubuntu: svg('<circle cx="16" cy="16" r="13" fill="#e95420"/><circle cx="16" cy="16" r="6.2" fill="none" stroke="#fff" stroke-width="2.4"/><circle cx="22.5" cy="16" r="2.2" fill="#fff"/><circle cx="12.7" cy="10.4" r="2.2" fill="#fff"/><circle cx="12.7" cy="21.6" r="2.2" fill="#fff"/>'),
  mint: svg('<path d="M6 6h14a6 6 0 0 1 6 6v8a6 6 0 0 1-6 6H12a6 6 0 0 1-6-6V6z" fill="#69b53f"/><path d="M10.5 11v8.5a2 2 0 0 0 2 2h7a2 2 0 0 0 2-2v-4.5a2.5 2.5 0 0 0-4.2-1.8 2.5 2.5 0 0 0-4.3 1.8V19" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>'),
  cachyos: svg('<polygon points="16,3 27.5,9.5 27.5,22.5 16,29 4.5,22.5 4.5,9.5" fill="#0d9488"/><path d="M21 12.2 16 9.3 10.5 12.5v7L16 22.7l5-2.9" fill="none" stroke="#5eead4" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/><circle cx="22" cy="16" r="2" fill="#ccfbf1"/>'),
  debian: svg('<circle cx="16" cy="16" r="13" fill="#a80030"/><path d="M18.5 18.2c-2.5 1-5-.4-5.4-2.8-.4-2.4 1.3-4.6 3.7-4.8 3-.2 5.2 2.4 4.8 5.5-.5 4.1-4.5 6.8-8.6 5.9-4.5-1-7-5.7-5.7-10.1" fill="none" stroke="#fff" stroke-width="2.3" stroke-linecap="round"/>'),
  centos: svg('<rect x="5" y="5" width="10" height="10" rx="2" fill="#932279"/><rect x="17" y="5" width="10" height="10" rx="2" fill="#efa724"/><rect x="5" y="17" width="10" height="10" rx="2" fill="#262577"/><rect x="17" y="17" width="10" height="10" rx="2" fill="#9cca2e"/><polygon points="16,9 23,16 16,23 9,16" fill="none" stroke="#fff" stroke-width="2"/>'),
  popos: svg('<circle cx="16" cy="16" r="13" fill="#48b9c7"/><path d="M10.5 21V10.5h4.2a3.3 3.3 0 0 1 0 6.6h-4.2" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/><line x1="21.5" y1="10.5" x2="21.5" y2="17" stroke="#fff" stroke-width="2.6" stroke-linecap="round"/><circle cx="21.5" cy="21" r="1.5" fill="#fff"/>'),
  fedora: svg('<circle cx="16" cy="16" r="13" fill="#294172"/><path d="M19.5 11.5a3 3 0 1 0-3 3v4a3 3 0 1 1-3-3h5.5" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round"/>'),
  arch: svg('<path d="M16 4c-2.2 5.5-5.8 14.5-10.5 23 3.2-1.8 6.4-2.8 9.2-3.1-.3-.8-.5-1.7-.4-2.6.2-1.9 1.5-3.3 3-3.2 1.5.1 2.5 1.7 2.3 3.6-.1.8-.3 1.5-.6 2.1 2.7.4 5.7 1.3 8.5 3.2C22.8 18.5 18.2 9.5 16 4z" fill="#1793d1"/>'),
  batocera: svg('<rect x="3" y="8" width="26" height="16" rx="7" fill="#5b21b6" stroke="#a78bfa" stroke-width="1.5"/><path d="M10.5 13v6M7.5 16h6" stroke="#fff" stroke-width="2.2" stroke-linecap="round"/><circle cx="20.5" cy="14.5" r="1.5" fill="#f43f5e"/><circle cx="23.5" cy="17.5" r="1.5" fill="#38bdf8"/>'),
  recalbox: svg('<rect x="4" y="4" width="24" height="24" rx="5" fill="#dc2626"/><rect x="8" y="9" width="16" height="14" rx="3" fill="#18181b"/><path d="M12.5 13.5v5M10 16h5" stroke="#fff" stroke-width="2" stroke-linecap="round"/><circle cx="19.5" cy="14.8" r="1.4" fill="#facc15"/><circle cx="21.5" cy="17.2" r="1.4" fill="#4ade80"/>'),
  discord: svg('<rect x="3" y="3" width="26" height="26" rx="7" fill="#5865f2"/><path d="M22.5 10.7a12.8 12.8 0 0 0-3.2-1l-.4.8a11.7 11.7 0 0 0-5.8 0l-.4-.8a12.8 12.8 0 0 0-3.2 1c-2 3-2.6 6-2.3 9a13 13 0 0 0 4 2l.8-1.3a8.5 8.5 0 0 1-1.3-.6l.3-.2a9.1 9.1 0 0 0 8 0l.3.2c-.4.2-.8.4-1.3.6l.8 1.3a13 13 0 0 0 4-2c.3-3.4-.5-6.4-2.3-9zM13.1 17.8c-.8 0-1.4-.7-1.4-1.6s.6-1.6 1.4-1.6 1.4.7 1.4 1.6-.6 1.6-1.4 1.6zm5.8 0c-.8 0-1.4-.7-1.4-1.6s.6-1.6 1.4-1.6 1.4.7 1.4 1.6-.6 1.6-1.4 1.6z" fill="#fff"/>'),
  afterburner: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#dc2626"/><path d="M16 7 24 23h-4.2l-3.8-8-3.8 8H8L16 7z" fill="#fff"/><rect x="13" y="18" width="6" height="2.4" fill="#fde047"/>'),
  rtss: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#0f172a" stroke="#38bdf8" stroke-width="1.5"/><path d="M7 21V11h5a3 3 0 0 1 0 6H9.5m2.5 0 3 4M18 11h7m-3.5 0v10" fill="none" stroke="#38bdf8" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>'),
  epic: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#18181b" stroke="#a1a1aa" stroke-width="1.4"/><path d="M10 8h12v3h-8.5v3.5h7.5v3h-7.5V21H22v3H10V8z" fill="#fff"/>'),
  lol: svg('<circle cx="16" cy="16" r="13" fill="#0a2540" stroke="#c89b3c" stroke-width="2"/><path d="M12 8h4v12.5h6V24H12V8z" fill="#f0e6d2"/>'),
  obs: svg('<circle cx="16" cy="16" r="13" fill="#18181b" stroke="#e4e4e7" stroke-width="1.5"/><circle cx="16" cy="11.5" r="4" fill="none" stroke="#fff" stroke-width="2.2"/><circle cx="12" cy="18.8" r="4" fill="none" stroke="#fff" stroke-width="2.2"/><circle cx="20" cy="18.8" r="4" fill="none" stroke="#fff" stroke-width="2.2"/>'),
  streamlabs: svg('<rect x="3" y="3" width="26" height="26" rx="7" fill="#0d9488"/><path d="M9 19c1-6 6-10 13-10-1 6-5 10-10 11l-3-1z" fill="#5eead4"/>'),
  adobe: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#e11d48"/><path d="M18.2 8H24v16l-5.8-16zM13.8 8H8v16l5.8-16zM16 14.5 19.8 24h-2.6l-1.1-3h-2.5L16 14.5z" fill="#fff"/>'),
  bambu: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#16a34a"/><path d="M11 8h3.5v16H11V8zm6.5 0H21v7l-3.5 2V8zm0 11L21 17v7h-3.5v-5z" fill="#fff"/>'),
  slicer: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#0284c7"/><polygon points="16,7 24,11.5 24,20.5 16,25 8,20.5 8,11.5" fill="none" stroke="#fff" stroke-width="2"/><line x1="16" y1="16" x2="16" y2="25" stroke="#fff" stroke-width="2"/><line x1="16" y1="16" x2="24" y2="11.5" stroke="#fff" stroke-width="2"/><line x1="16" y1="16" x2="8" y2="11.5" stroke="#fff" stroke-width="2"/>'),
  cura: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#2563eb"/><path d="M21 11.5A6.5 6.5 0 1 0 21 20.5" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"/>'),
  prusa: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#ea580c"/><path d="M11 23V9h6a4.5 4.5 0 0 1 0 9h-6" fill="none" stroke="#fff" stroke-width="2.8" stroke-linecap="round" stroke-linejoin="round"/>'),
  music: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#7c3aed"/><path d="M13 20.5V10.5l9-2v10" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="11" cy="21" r="2.3" fill="#fff"/><circle cx="20" cy="19" r="2.3" fill="#fff"/>'),
  audacity: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#1d4ed8"/><path d="M8 18a8 8 0 0 1 16 0" fill="none" stroke="#fff" stroke-width="2.4"/><rect x="7" y="16" width="3" height="6" rx="1.5" fill="#fff"/><rect x="22" y="16" width="3" height="6" rx="1.5" fill="#fff"/><path d="M11 19l2-4 2 5 2-6 2 5 2-3" fill="none" stroke="#facc15" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>'),
  clonehero: svg('<circle cx="16" cy="16" r="13" fill="#1e1b4b" stroke="#818cf8" stroke-width="1.6"/><circle cx="10.5" cy="16" r="2.2" fill="#22c55e"/><circle cx="16" cy="11.5" r="2.2" fill="#ef4444"/><circle cx="21.5" cy="16" r="2.2" fill="#eab308"/><circle cx="16" cy="20.5" r="2.2" fill="#38bdf8"/>'),
  osu: svg('<circle cx="16" cy="16" r="13" fill="#f472b6" stroke="#fff" stroke-width="2"/><circle cx="16" cy="16" r="5" fill="none" stroke="#fff" stroke-width="2.4"/>'),
  hyte: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#0f172a" stroke="#f43f5e" stroke-width="1.6"/><path d="M9 9v14M23 9v14M9 16h14" stroke="#fff" stroke-width="2.8" stroke-linecap="round"/><circle cx="16" cy="16" r="2.2" fill="#f43f5e"/>'),
  logitech: svg('<circle cx="16" cy="16" r="13" fill="#00b8fc"/><path d="M21 15.5h-5.5v2.6h3a4.2 4.2 0 1 1-1.3-4.7l2-2A7 7 0 1 0 21 15.5z" fill="#0b1324"/>'),
  corsair: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#18181b" stroke="#facc15" stroke-width="1.6"/><path d="M9 22c2-7 5-12 10-13-2 4-2 8-1 13-3-1-6-1-9 0zm8-1c1-5 3-8 6-10-1 4-1 7 0 10-2-.5-4-.5-6 0z" fill="#facc15"/>'),
  razer: svg('<circle cx="16" cy="16" r="13" fill="#09090b" stroke="#22c55e" stroke-width="1.8"/><path d="M10 12c2-2 5-2 6 1s4 3 6 1M10 20c2 2 5 2 6-1s4-3 6-1" fill="none" stroke="#22c55e" stroke-width="2.3" stroke-linecap="round"/>'),
  hyperx: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#dc2626"/><path d="M8.5 10v12M14.5 10v12M8.5 16h6M18 10l5.5 12M23.5 10 18 22" stroke="#fff" stroke-width="2.3" stroke-linecap="round"/>'),
  steelseries: svg('<circle cx="16" cy="16" r="13" fill="#f97316"/><circle cx="16" cy="16" r="5" fill="none" stroke="#fff" stroke-width="2.4"/><circle cx="16" cy="8.5" r="1.8" fill="#fff"/><circle cx="22.5" cy="19.5" r="1.8" fill="#fff"/><circle cx="9.5" cy="19.5" r="1.8" fill="#fff"/>'),
  elgato: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#1d4ed8"/><rect x="8" y="9" width="4.5" height="4.5" rx="1" fill="#fff"/><rect x="13.8" y="9" width="4.5" height="4.5" rx="1" fill="#93c5fd"/><rect x="19.5" y="9" width="4.5" height="4.5" rx="1" fill="#fff"/><rect x="8" y="15.5" width="4.5" height="4.5" rx="1" fill="#93c5fd"/><rect x="13.8" y="15.5" width="4.5" height="4.5" rx="1" fill="#fff"/><rect x="19.5" y="15.5" width="4.5" height="4.5" rx="1" fill="#93c5fd"/>'),
  rgb: svg('<circle cx="16" cy="16" r="13" fill="#111827" stroke="#c084fc" stroke-width="1.6"/><circle cx="16" cy="11.5" r="3.8" fill="#ef4444"/><circle cx="12" cy="18.5" r="3.8" fill="#22c55e"/><circle cx="20" cy="18.5" r="3.8" fill="#3b82f6"/>'),
  mixer: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#0f766e"/><path d="M10 9v14M16 9v14M22 9v14" stroke="#99f6e4" stroke-width="2" stroke-linecap="round"/><circle cx="10" cy="14" r="2.3" fill="#fff"/><circle cx="16" cy="19" r="2.3" fill="#fff"/><circle cx="22" cy="12" r="2.3" fill="#fff"/>'),
  jdownloader: svg('<circle cx="16" cy="16" r="13" fill="#0284c7"/><path d="M16 8v11m0 0-4.5-4.5M16 19l4.5-4.5M10 22h12" stroke="#facc15" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"/>'),
  applemusic: svg('<rect x="3" y="3" width="26" height="26" rx="7" fill="#fa243c"/><path d="M13 20.5V10.5l9-2v10" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/><circle cx="11" cy="21" r="2.4" fill="#fff"/><circle cx="20" cy="19" r="2.4" fill="#fff"/>'),
  deluge: svg('<circle cx="16" cy="16" r="13" fill="#1e3a8a"/><path d="M16 6.5C12 12 10 15.2 10 18.5a6 6 0 0 0 12 0c0-3.3-2-6.5-6-12z" fill="#60a5fa"/>'),
  dbeaver: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#44403c"/><ellipse cx="16" cy="11" rx="7" ry="3" fill="none" stroke="#f5f5f4" stroke-width="2"/><path d="M9 11v10c0 1.7 3.1 3 7 3s7-1.3 7-3V11M9 16c0 1.7 3.1 3 7 3s7-1.3 7-3" fill="none" stroke="#f5f5f4" stroke-width="2"/>'),
  curseforge: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#18181b" stroke="#f97316" stroke-width="1.6"/><path d="M8 10h16l-2 4.5H14l1 3h6l-1.5 3.5H11l-1-6.5L8 10z" fill="#f97316"/>'),
  bruno: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#f59e0b"/><circle cx="12" cy="14" r="1.8" fill="#1c1917"/><circle cx="20" cy="14" r="1.8" fill="#1c1917"/><path d="M12.5 19.5c1.8 1.5 5.2 1.5 7 0" fill="none" stroke="#1c1917" stroke-width="2.2" stroke-linecap="round"/><path d="M8 11l3-3M24 11l-3-3" stroke="#1c1917" stroke-width="2.4" stroke-linecap="round"/>'),
  postman: svg('<circle cx="16" cy="16" r="13" fill="#ff6c37"/><path d="M11 21l9-9m0 0h-6m6 0v6" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>'),
  winscp: svg('<rect x="3" y="3" width="26" height="26" rx="6" fill="#15803d"/><path d="M8 13h11m0 0-3-3m3 3-3 3M24 19H13m0 0 3-3m-3 3 3 3" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>'),
  wireguard: svg('<circle cx="16" cy="16" r="13" fill="#88171a"/><path d="M10 16c0-4 3-7 6-7s6 3 6 7-3 7-6 7c-1.8 0-3.4-.8-4.5-2" fill="none" stroke="#fff" stroke-width="2.3" stroke-linecap="round"/><circle cx="16" cy="16" r="2.2" fill="#fca5a5"/>')
};

export const osIcon = (id: string) => osIcons[id] || '';
