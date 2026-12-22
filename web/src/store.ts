import { useSyncExternalStore } from "react";

export type BackupItem = { id: string; label: string; group: string; path: string; present: boolean; running: string[]; onSystemDrive: boolean; drive?: string; custom?: boolean };
export type Rule = { id: string; label: string; group: string; description: string; active: boolean; requiresAdmin?: boolean; presets?: string[] };
export type AppItem = { id: string; name: string; group: string; category?: string; source: string; portable?: boolean; description?: string };
export type Runtime = { id: string; name: string; group: string; description: string; gamingPack?: boolean };
export type UserFolder = { key: string; label: string; subfolder: string; current: string; cloud: boolean; onSystemDrive: boolean; drive?: string };
export type FolderSummary = { layout: string; separateDrives: string[]; separateCount: number; systemCount: number; systemDrive: string; cloudCount: number; suggestedBackupOnFoldersDrive?: string; primarySeparateDrive?: string };
export type Local = {
  admin: boolean; winget: boolean; driverTab?: number | null; backup: BackupItem[]; folders: UserFolder[]; folderSummary?: FolderSummary; apps: AppItem[]; debloat: Rule[]; tweaks: Rule[];
  inbox: { id: string; label: string }[]; runtimes: Runtime[]; windowsVersions: { id: string; name: string; description: string; tag: string; era?: string; supportsUnattend: boolean; architectures?: string[] }[];
  linuxDistros: { id: string; name: string; description: string; category: string }[];
};
export type Volume = { root: string; label?: string; size: number; free: number; separate?: boolean | null };
export type Hardware = { os: string; build: number; manufacturer: string; board: string; cpu?: string; gpus?: string[]; memory?: number; volumes: Volume[]; recent?: string; suggestedBackup?: string };
export type Version = { installed?: string | null; latest?: string | null };
export type Target = { id: string; label: string; group: string; path?: string; count: number };
export type Snapshot = { root: string; files: number; created?: string; issues?: number; targets: Target[] };
export type Drive = { number: number; friendlyName?: string; size: number; letters?: string[] };
export type Iso = { name: string; path: string; size: number; imageFile: string; imageSize: number; needsSplit: boolean; editions?: string[] };
export type LinuxImage = { name: string; path: string; size: number; format: string; compressed: boolean };
export type AsusDriver = { id: string; name: string; category: string; version: string; date: string; match: string };
export type UpdateDriver = { id: string; name: string; class: string; hardwareId?: string; provider: string; downloaded: boolean };
export type InstalledApp = { id: string; name: string; publisher?: string; version?: string; installDate?: string };
export type Wizard = { formattedDetected?: boolean; planPath?: string; currentGuid?: string; plan?: { sourceBoard?: string; debloatPreset?: string; debloatIds?: string[]; selectedApps?: string[]; folderBase?: string; backupManifest?: string; sheet?: Sheet } };
export type SheetPart = { disk: number; number: number; name: string; letter: string; label: string; size: number; sizeText: string; delete: boolean; encrypted: boolean };
export type Sheet = { pc: string; os: string; activated: boolean | null; disks: { number: number; name: string; sizeText: string; usb: boolean; parts: SheetPart[] }[]; checks: { name: string; ok: boolean | null; detail: string }[]; win11: boolean | null; warnings: string[]; text: string; qr?: string | null };

export type Page = "easy" | "home" | "backup" | "usb" | "restore" | "folders" | "drivers" | "apps" | "windows" | "activity";
export type Group = "backup" | "restore" | "folders" | "asus" | "updates" | "apps" | "inbox" | "tweaks" | "debloat" | "runtimes" | "postApps";
export type EasyChoice = { os: string; usbStage: "os" | "sheet" | "auto" | "custom" | "drive"; target: "this" | "other"; hardwareSeeded?: boolean; backup: string; backupStage: "pick" | "items"; post: Set<string>; backupSeeded?: boolean; appsSeeded?: boolean; postSeeded?: boolean };
export type UnattendKey = "bypassRequirements" | "bypassMicrosoftAccount" | "skipPrivacy" | "disableTelemetry" | "disableAiBloat" | "removeBloatApps" | "gamingPerformance" | "classicExplorer" | "copyAppToUsb";

export const sets = Object.fromEntries(["backup", "restore", "folders", "asus", "updates", "apps", "inbox", "tweaks", "debloat", "runtimes", "postApps"].map(k => [k, new Set<string>()])) as Record<Group, Set<string>>;

const initial = {
  mode: "easy" as "easy" | "advanced", easyStep: 1, returnEasyStep: null as number | null, biosBrand: null as string | null,
  page: "easy" as Page, tab: "asus", windowsTab: "debloat", usbTab: "windows", appsTab: "catalog", busy: false, scan: false, first: true,
  local: null as Local | null, hardware: null as Hardware | null, versions: null as Record<string, Version> | null, inbox: null as string[] | null,
  asus: null as AsusDriver[] | null, updates: null as UpdateDriver[] | null, installedApps: null as InstalledApp[] | null,
  errors: {} as Record<string, string>, backupPath: "", folderPath: "", downloads: "", backupFilter: "", backupGroup: "all", appFilter: "", appGroup: "all", debloatGroup: "all", installedFilter: "",
  showMissing: false, replace: false, snapshot: null as Snapshot | null, claimSnapshot: false, logs: [] as string[], job: null as string | null,
  iso: null as Iso | null, isoWatch: false, linuxImage: null as LinuxImage | null, usbDrives: null as Drive[] | null, usbDisk: null as number | null, usbCreated: false, sheet: null as Sheet | null, backupIssues: 0,
  selfUpdate: null as { available?: boolean; latest?: string; url?: string } | null, wizard: null as Wizard | null, firmware: null as { uefi?: boolean } | null, guide: null as { svg?: string } | null,
  planDest: "", planDraft: { debloatPreset: "recommended", installGamingRuntimes: true, copyExe: true, usbSavedPath: "" },
  easyChoice: null as EasyChoice | null, theme: "dark" as "dark" | "light",
  help: null as { key: string; title: string; desc: string } | null, arch: null as { name: string; done: (arch: string) => void } | null,
  unattend: { bypassRequirements: true, bypassMicrosoftAccount: true, skipPrivacy: true, disableTelemetry: true, disableAiBloat: true, removeBloatApps: true, gamingPerformance: true, classicExplorer: true, copyAppToUsb: true, localUser: "" } as Record<UnattendKey, boolean> & { localUser: string },
};
export type AppState = typeof initial;
export const state: AppState = initial;

let version = 0;
const listeners = new Set<() => void>();
/** El estado se modifica directo y después se llama a render() para avisarle a React. */
export function render() { version++; listeners.forEach(f => f()); }
export function useApp() { useSyncExternalStore(cb => { listeners.add(cb); return () => listeners.delete(cb); }, () => version); return state; }
export function patch(values: Partial<AppState>) { Object.assign(state, values); render(); }

type Message = { kind: string; id: number; error?: string; result?: unknown; message: string; title: string; canceled?: boolean };
const requests = new Map<number, { resolve: (v: never) => void; reject: (e: Error) => void }>();
let requestId = 0;
export let onMessage: { handler: (m: Message) => void } = { handler: () => {} };
declare global { interface Window { __lapiReceive?: (m: Message) => void } }
window.__lapiReceive = m => {
  if (m.kind !== "reply") return onMessage.handler(m);
  const pending = requests.get(m.id);
  requests.delete(m.id);
  if (m.error) pending?.reject(new Error(m.error)); else pending?.resolve(m.result as never);
};
export function call<T = unknown>(action: string, data: unknown = {}): Promise<T> {
  if (!window.ipc) return Promise.reject(new Error("Abrí esta interfaz con LapiFormateo.exe."));
  return new Promise<T>((resolve, reject) => {
    const id = ++requestId;
    requests.set(id, { resolve: resolve as (v: never) => void, reject });
    window.ipc!.postMessage(JSON.stringify({ id, action, data }));
  });
}

const number = new Intl.NumberFormat("es-AR");
export const gb = (bytes: number) => number.format(Math.round(bytes / 1073741824)) + " GB";
const norm = (v?: string | null) => String(v || "").trim().replace(/^v/i, "").toLowerCase();
export const hasUpdate = (v?: Version) => Boolean(v?.installed && v.latest && v.installed !== "Instalado" && norm(v.installed) !== norm(v.latest));
export const isAdmin = () => Boolean(state.local?.admin);
export function easy(): EasyChoice {
  return (state.easyChoice ??= { os: "win11", usbStage: "os", target: "this", backup: state.snapshot ? "done" : "make", backupStage: "pick", post: new Set(["debloat", "runtimes", "apps"]) });
}
