import { confirm, toast, toastError } from "./kit/feedback";
import {
  call, easy, gb, isAdmin, onMessage, render, sets, state, type AppItem, type AppState, type BackupItem, type Group, type InstalledApp, type Iso, type LinuxImage, type Page, type Snapshot, type UnattendKey,
} from "./store";
import { createElement } from "react";

const ask = (title: string, text: string, ok = "Confirmar", danger = false) => confirm({ title, ok, danger, body: createElement("p", { className: "whitespace-pre-line" }, text) });
const ids = (group: Group) => [...sets[group]];
const chooseFolder = (initial?: string) => call<string | null>("chooseFolder", { initial });
type Outcome = { issues?: number } | null;
function report(result: Outcome, good: string) { if (result) toast(result.issues ? `${result.issues} incidencias. Revisá Actividad.` : good, result.issues ? "err" : "ok"); }
/** Corre una acción y muestra el error si falla. */
export const run = (action: () => unknown) => { Promise.resolve().then(action).catch(toastError); };

export async function discover<K extends keyof AppState>(key: K, action: string = key): Promise<AppState[K] | null> {
  try {
    const result = await call<AppState[K]>(action);
    state[key] = result;
    if (key === "asus" || key === "updates") {
      const chosen = sets[key as "asus" | "updates"];
      const available = new Set((result as { id: string }[]).map(i => i.id));
      for (const id of chosen) if (!available.has(id)) chosen.delete(id);
    }
    delete state.errors[key];
    return result;
  } catch (e) {
    state.errors[key] = (e as Error).message;
    return null;
  } finally { render(); }
}

export function navigate(page: Page, tab?: string) { state.page = page; if (tab && page === "drivers") state.tab = tab; render(); }
export function goStep(step: number) { Object.assign(state, { mode: "easy", returnEasyStep: null, page: "easy", easyStep: step }); render(); }
export function setMode(mode: "easy" | "advanced") { Object.assign(state, { mode, returnEasyStep: null, page: mode === "easy" ? "easy" : "home" }); render(); }
export function jumpAdvanced(page: Page) { if (state.mode === "easy") state.returnEasyStep = state.easyStep; state.mode = "advanced"; navigate(page); }
export const returnEasy = () => goStep(state.returnEasyStep ?? state.easyStep);
export function toggle(group: Group, id: string, on = !sets[group].has(id)) { if (on) sets[group].add(id); else sets[group].delete(id); render(); }
export function toggleMany(group: Group, list: string[], on: boolean) { for (const id of list) if (on) sets[group].add(id); else sets[group].delete(id); render(); }

export function setTheme(theme: "dark" | "light") {
  state.theme = theme;
  document.documentElement.dataset.theme = theme;
  localStorage.setItem("theme", theme);
  call("theme", { dark: theme === "dark" }).catch(() => {});
  render();
}

// ── Sesión: sobrevive al reinicio como administrador ────────────────────────
type Session = Partial<Omit<AppState, "easyChoice">> & { easyChoice?: Record<string, unknown> & { post?: string[] }; sets?: Record<string, string[]> };
const KEEP = ["mode", "page", "tab", "easyStep", "planDraft", "planDest", "unattend", "backupPath", "folderPath", "iso", "usbDisk", "sheet"] as const;
export async function relaunchAdmin() {
  const c = easy();
  const data = { ...Object.fromEntries(KEEP.map(k => [k, state[k]])), easyChoice: { ...c, post: [...c.post] }, sets: Object.fromEntries(Object.entries(sets).map(([k, v]) => [k, [...v]])) };
  await call("saveSession", { data });
  try { await call("elevate"); }
  catch { await call("loadSession").catch(() => null); throw new Error("No se pudo abrir como administrador. Si apareció el aviso de Windows, tocá «Sí»."); }
}
function applySession(x: Session) {
  for (const k of KEEP) if (x[k] !== undefined && x[k] !== null) Object.assign(state, { [k]: x[k] });
  if (x.easyChoice) state.easyChoice = { ...x.easyChoice, post: new Set(x.easyChoice.post || []) } as never;
  for (const [k, v] of Object.entries(x.sets || {})) { const set = sets[k as Group]; if (set) { set.clear(); v.forEach(id => set.add(id)); } }
}

export async function scan() {
  if (state.scan) return;
  state.scan = true;
  render();
  const local = discover("local").then(result => {
    if (!result) return;
    if (!state.backupPath && result.folderSummary?.suggestedBackupOnFoldersDrive) { state.backupPath = result.folderSummary.suggestedBackupOnFoldersDrive; render(); }
    if (state.first && result.driverTab != null) { state.mode = "advanced"; navigate("drivers", ["asus", "updates", "offline"][result.driverTab]); }
  });
  const session = state.first ? await call<Session | null>("loadSession").catch(() => null) : null;
  if (session) { applySession(session); render(); toast("Abierto como administrador. Tus elecciones siguen ahí."); }
  const hardware = discover("hardware").then(async result => {
    if (!result) return;
    if (!state.backupPath && result.suggestedBackup) { state.backupPath = result.suggestedBackup; render(); }
    if (result.recent && !state.snapshot && !state.claimSnapshot) {
      try { const snap = await call<Snapshot>("loadSnapshot", { path: result.recent }); if (!state.claimSnapshot) state.snapshot = snap; } catch (e) { state.logs.push((e as Error).message); }
      render();
    }
  });
  await Promise.all([local, hardware, discover("versions"), discover("inbox"), discover("asus"), discover("updates"), discover("usbDrives"), discover("selfUpdate", "checkUpdate"), discover("wizard", "wizardStatus"), discover("firmware"), discover("guide")]);
  if (session) applySession(session);
  if (state.first && state.wizard?.formattedDetected && !session) {
    Object.assign(state, { mode: "easy", page: "easy", easyStep: 5 });
    const plan = state.wizard.plan;
    if (plan?.folderBase && !state.folderPath) state.folderPath = plan.folderBase;
    if (plan?.backupManifest && !state.snapshot) call<Snapshot | null>("loadSnapshot", { path: plan.backupManifest }).then(s => { if (s) { state.snapshot = s; render(); } }).catch(() => {});
    toast("Esta PC se formateó hace poco. Seguí con el último paso.");
  }
  state.first = false;
  state.scan = false;
  render();
}

// ── Selecciones rápidas y perfiles ──────────────────────────────────────────
const PRESETS: Record<string, (i: BackupItem) => boolean> = {
  safe: i => i.onSystemDrive,
  essential: i => ["Navegadores", "IA local", "IA y editores", "Configuraciones", "Utilidades y sistema"].includes(i.group),
  gaming: i => ["Periféricos y RGB", "Juegos de ritmo", "Juegos y emuladores", "Streaming y diseño", "Música y audio"].includes(i.group),
  dev: i => ["Desarrollo y credenciales", "IA y editores", "Configuraciones"].includes(i.group),
  userC: i => i.group === "Archivos personales" && i.onSystemDrive,
  none: () => false,
};
export function presetBackup(preset: string) {
  sets.backup.clear();
  for (const i of state.local?.backup ?? []) if (i.present && PRESETS[preset](i)) sets.backup.add(i.id);
  state.backupGroup = "all";
  render();
}
export const rulesFor = (preset: string) => { const rules = state.local?.debloat ?? []; return preset === "custom" ? rules.filter(r => sets.debloat.has(r.id)) : preset === "none" ? [] : rules.filter(r => r.presets?.includes(preset)); };
export function postRules(preset: string) { const planned = state.wizard?.plan?.debloatIds; return preset === "custom" && planned?.length ? (state.local?.debloat ?? []).filter(r => planned.includes(r.id)) : rulesFor(preset); }
export function postApps() {
  const byId = new Map((state.local?.apps ?? []).map(a => [a.id, a]));
  return (state.wizard?.plan?.selectedApps ?? []).map(id => ({ id, name: byId.get(id)?.name || id, group: byId.get(id)?.group || "Programas" }));
}
function seedCustom(preset: string) {
  const base = preset === "custom" || preset === "none" ? (state.local?.debloat ?? []).filter(r => r.presets?.length) : rulesFor(preset);
  sets.debloat.clear();
  for (const r of base) sets.debloat.add(r.id);
}
export function choosePlanPreset(preset: string) {
  if (preset === "custom" && state.planDraft.debloatPreset !== "custom" && !sets.debloat.size) seedCustom("custom");
  state.planDraft.debloatPreset = preset;
  state.planDraft.usbSavedPath = "";
  render();
}
/** En el modo fácil, tocar un ajuste convierte el perfil elegido en uno personalizado. */
export function easyPick(group: Group, list: string[], on: boolean) {
  if (group === "debloat" && state.planDraft.debloatPreset !== "custom") { seedCustom(state.planDraft.debloatPreset); state.planDraft.debloatPreset = "custom"; }
  if (group === "debloat" || group === "apps") state.planDraft.usbSavedPath = "";
  toggleMany(group, list, on);
}
export function presetDebloat(preset: string) {
  sets.debloat.clear();
  for (const r of state.local?.debloat ?? []) if (r.presets?.includes(preset) && (!r.requiresAdmin || isAdmin())) sets.debloat.add(r.id);
  state.debloatGroup = "all";
  render();
  toast(`Perfil marcado: ${sets.debloat.size} ajustes.`);
}
export function presetRuntimes(preset: string) {
  sets.runtimes.clear();
  for (const r of state.local?.runtimes ?? []) if ((preset === "gaming" && r.gamingPack) || (preset === "vc" && r.id.includes("VCRedist")) || (preset === "dotnet" && r.id.includes("DotNet"))) sets.runtimes.add(r.id);
  render();
}
export function setUnattend(key: UnattendKey, on: boolean) { state.unattend[key] = on; render(); }
export const open = (link: string, id?: string) => call("open", { link, id });

// ── USB ─────────────────────────────────────────────────────────────────────
let isoTimer: ReturnType<typeof setInterval> | undefined;
function watchIso(on: boolean) {
  state.isoWatch = on;
  clearInterval(isoTimer);
  if (!on) return;
  const started = Date.now();
  isoTimer = setInterval(async () => {
    if (Date.now() - started > 3 * 3600e3) { watchIso(false); return render(); }
    const found = await call<Iso | null>("findIso", { os: easy().os }).catch(() => null);
    if (!state.isoWatch || !found || found.path === state.iso?.path) return;
    watchIso(false);
    toast(`Encontré la ISO: ${found.name}. Revisándola…`);
    try { state.iso = await call<Iso>("inspectIso", { path: found.path }); toast(`ISO lista: ${state.iso.name}`); } catch (e) { toastError(e); }
    render();
  }, 4000);
}
export async function chooseIso() { const info = await call<Iso | null>("chooseIso"); if (info) { watchIso(false); state.iso = info; toast(`ISO cargada: ${info.name}`); render(); } }
export async function chooseLinuxImage() { const info = await call<LinuxImage | null>("chooseLinuxImage"); if (info) { state.linuxImage = info; render(); } }
export async function refreshUsb() { await discover("usbDrives"); if (state.usbDisk != null && !state.usbDrives?.some(d => d.number === state.usbDisk)) state.usbDisk = null; render(); }
export async function exportUnattend() {
  const path = await chooseFolder();
  if (!path) return;
  const res = await call<{ path: string } | null>("exportUnattend", { path, ...state.unattend });
  if (res) toast(`Archivos guardados en ${res.path}`);
}
const usbWarning = (what: string) => { const d = state.usbDrives!.find(x => x.number === state.usbDisk)!; return `Se borra TODO lo que tenga este pendrive:\n\n${d.friendlyName || "Pendrive"} (${gb(d.size)}, disco ${d.number})\n\n${what}`; };
/** Lee los discos y los requisitos de esta PC y deja elegidas las opciones que correspondan. */
export async function loadSheet() {
  await discover("sheet");
  if (state.errors.sheet) throw new Error(state.errors.sheet);
  seedHardware();
}
export function seedHardware() {
  const c = easy();
  // El instalador de Windows 10 no pide TPM: ahí la opción no cambia nada.
  state.unattend.bypassRequirements = c.os === "win10" || c.target === "other" || state.sheet?.win11 !== true;
  c.hardwareSeeded = true;
  render();
}
export function chooseOs(os: string) {
  const c = easy();
  if (c.os === os) return;
  if (os === "win11" || os === "win10") { state.iso = null; state.unattend.disableTelemetry = os === "win11"; c.hardwareSeeded = false; }
  c.os = os;
  render();
}
export async function openEsu() {
  const res = await call<{ prepared: boolean }>("esu");
  toast(res.prepared ? "Buscá «Inscribirse ahora» en Windows Update." : "Si no ves «Inscribirse ahora», abrí LapiFormateo como administrador y probá de nuevo.");
}
export async function createUsb(confirmed = false) {
  const drive = state.usbDrives?.find(d => d.number === state.usbDisk);
  if (!drive || !state.iso) return;
  if (!confirmed && !(await ask("Borrar y crear el USB", usbWarning(`ISO: ${state.iso.name}\n\nQueda listo para arrancar en modo UEFI, con las opciones que elegiste.`), "Borrar y crear", true))) return;
  state.usbCreated = false;
  const res = await call<{ path: string } | null>("createUsb", { diskNumber: drive.number, isoPath: state.iso.path, ...state.unattend });
  if (res) {
    state.usbCreated = true;
    // El pendrive se borró: el plan que tuviera ya no está.
    state.planDraft.usbSavedPath = "";
    state.planDest = `${res.path.replace(/\\+$/, "")}\\LapiFormateo`;
    toast(`USB listo en ${res.path}`);
  }
  await discover("usbDrives");
  await discover("wizard", "wizardStatus");
}
export async function flashLinuxUsb() {
  const drive = state.usbDrives?.find(d => d.number === state.usbDisk);
  if (!drive || !state.linuxImage) return;
  if (!(await ask("Borrar y grabar el USB", usbWarning(`Imagen: ${state.linuxImage.name} (${state.linuxImage.format})\n\nSe graba tal cual, en modo directo (DD).`), "Borrar y grabar", true))) return;
  const res = await call<{ drive: string } | null>("flashLinuxUsb", { diskNumber: drive.number, imagePath: state.linuxImage.path });
  if (res) toast(`Imagen grabada en ${res.drive}`);
  await discover("usbDrives");
}
export async function openWinIso(id: string) {
  const win = state.local?.windowsVersions.find(w => w.id === id);
  if (!win) return;
  let arch = "";
  if ((win.architectures?.length ?? 0) > 1 && !win.supportsUnattend) {
    arch = await new Promise<string>(done => { state.arch = { name: win.name, done }; render(); });
    state.arch = null;
    render();
    if (arch === "cancel") return;
  }
  await call("open", { link: "winver", id: win.id, arch });
}

// ── Respaldo y restauración ─────────────────────────────────────────────────
export async function choosePath(field: "backupPath" | "folderPath") { const picked = await chooseFolder(state[field]); if (picked) { state[field] = picked; render(); } }
export async function addBackup(directory: boolean) {
  const item = await call<BackupItem | null>("add", { directory });
  if (!item || !state.local) return;
  state.local.backup = state.local.backup.filter(e => e.id !== item.id).concat(item);
  sets.backup.add(item.id);
  state.backupFilter = ""; state.backupGroup = "all";
  render();
}
/** Todo el pre-formateo de corrido. No toca el disco de Windows: eso se hace en el instalador. */
export async function runAuto() {
  const c = easy(), drive = state.usbDrives?.find(d => d.number === state.usbDisk);
  if (!drive || !state.iso || !state.sheet) return;
  if (!sets.backup.size) throw new Error("No hay nada marcado para guardar. Usá el modo paso a paso.");
  const same = (await call("diskCheck", { path: state.backupPath })) === true;
  if (same) throw new Error("El respaldo no puede ir en el disco de Windows, porque se borra. Elegí otra unidad.");
  if (drive.letters?.some(l => l[0] === state.backupPath[0].toUpperCase())) throw new Error("El respaldo no puede ir en el mismo pendrive que se va a borrar.");
  if (!(await ask("Preparar todo", usbWarning(`Después se guardan ${sets.backup.size} elementos en ${state.backupPath}, sin cifrar.\n\nTu disco no se borra ahora.`), "Borrar el pendrive y seguir", true))) return;
  await createUsb(true);
  if (!state.usbCreated) return;
  const before = state.snapshot;
  await backup(true);
  if (!state.snapshot || state.snapshot === before) return;
  const installed = (state.local?.apps ?? []).filter(a => state.versions?.[a.id]?.installed);
  for (const a of installed) sets.apps.add(a.id);
  c.appsSeeded = true;
  await savePlan();
  if (!state.planDraft.usbSavedPath) return;
  Object.assign(c, { usbStage: "os", os: "have", backupStage: "pick", backup: "done" });
  goStep(4);
}
export async function backup(confirmed = false) {
  const path = state.backupPath, selected = ids("backup");
  const same = (await call("diskCheck", { path })) === true;
  if (!confirmed && !(await ask("Crear respaldo", `Se copian ${selected.length} elementos a ${path}.\n\nLa copia queda sin cifrar.${same ? "\n\nOjo: esa carpeta está en el mismo disco físico que Windows." : ""}`, "Guardar", same))) return;
  const result = await call<{ manifest: string; issues?: number } | null>("backup", { path, ids: selected, allowSameDisk: same, skip: confirmed ? state.iso?.path : null });
  if (result) {
    state.claimSnapshot = true;
    state.backupIssues = result.issues ?? 0;
    sets.restore.clear();
    state.snapshot = await call<Snapshot>("loadSnapshot", { path: result.manifest });
    report(result, "Respaldo guardado.");
  }
  render();
}
export async function openSnapshot(recent = false) {
  state.claimSnapshot = true;
  const loaded = recent ? await call<Snapshot | null>("loadSnapshot", { path: state.hardware?.recent }) : await call<Snapshot | null>("openSnapshot");
  if (loaded) { sets.restore.clear(); state.snapshot = loaded; }
  render();
}
export async function restorePath(id: string) {
  const item = state.snapshot?.targets.find(t => t.id === id);
  const picked = item && (await call<string | null>("restorePath", { id, initial: item.path }));
  if (item && picked) { item.path = picked; sets.restore.add(id); render(); }
}
export const verify = async () => report(await call<Outcome>("verify"), "El respaldo está íntegro.");
export async function restore() {
  const selected = state.snapshot!.targets.filter(t => sets.restore.has(t.id));
  if (selected.some(t => !t.path)) throw new Error("Elegí el destino de los elementos personalizados.");
  if (!(await ask("Restaurar respaldo", `Se restauran ${selected.length} elementos.\n\n${state.replace ? "Los archivos distintos se reemplazan y queda una copia .bak." : "Lo que ya exista en esta PC no se pisa."}`, "Restaurar"))) return;
  report(await call<Outcome>("restore", { ids: selected.map(t => t.id), paths: Object.fromEntries(selected.map(t => [t.id, t.path])), replace: state.replace }), "Respaldo restaurado.");
}
export async function moveFolders(undo: boolean) {
  if (!(await ask(undo ? "Volver a las ubicaciones anteriores" : "Mover las carpetas", undo ? "Windows vuelve a usar las rutas de antes. Los archivos que creaste en el lugar nuevo quedan ahí." : `Se copia el contenido a ${state.folderPath} y Windows pasa a usar esa ubicación. Los originales se conservan.`))) return;
  report(await call<Outcome>(undo ? "undoFolders" : "move", { ids: ids("folders"), path: state.folderPath }), "Ubicaciones actualizadas.");
  await discover("local");
}

// ── Programas y librerías ───────────────────────────────────────────────────
export async function packages(install: boolean) {
  const selected = (state.local?.apps ?? []).filter(a => sets.apps.has(a.id));
  const path = install ? null : await chooseFolder(state.downloads);
  if (!install && !path) return;
  const manual = selected.filter((a: AppItem) => a.source === "Official").map(a => a.name);
  const details = [selected.map(a => a.name).join(", ")];
  if (selected.some(a => a.source === "WinGet")) details.push("WinGet acepta las licencias de los programas elegidos.");
  if (install && manual.length) details.push(`Estos se bajan y los instalás a mano: ${manual.join(", ")}.`);
  if (install && selected.some(a => a.source === "Web")) details.push("Las apps web quedan en el menú Inicio, en la carpeta Everything. Necesitan internet y algunas piden una cuenta de Puter.");
  if (!(await ask(install ? "Instalar programas" : "Descargar instaladores", details.join("\n\n"), install ? "Instalar" : "Descargar"))) return;
  if (path) state.downloads = path;
  report(await call<Outcome>("packages", { ids: ids("apps"), path, install }), "Listo. En Actividad está el detalle.");
  if (install) await discover("versions"); else render();
}
export async function installRuntimes() {
  const names = (state.local?.runtimes ?? []).filter(r => sets.runtimes.has(r.id)).map(r => r.name);
  if (await ask("Instalar librerías", names.join("\n"), "Instalar")) report(await call<Outcome>("installRuntimes", { ids: ids("runtimes") }), "Librerías instaladas.");
}
export async function enableNetFx3() {
  if (!(await ask("Activar .NET Framework 3.5", "Windows lo descarga y lo activa. Lo piden algunos juegos y programas viejos.", "Activar"))) return;
  const res = await call<{ message?: string } | null>("enableNetFx3");
  if (res) toast(res.message || ".NET Framework 3.5 activado.");
}
export async function uninstallApp(app: InstalledApp) {
  if (!(await ask("Desinstalar programa", `Se abre el desinstalador de ${app.name}${app.version ? ` (${app.version})` : ""}.`, "Desinstalar", true))) return;
  await call("uninstallApp", { id: app.id });
  toast(`Terminó el desinstalador de ${app.name}.`);
  await discover("installedApps");
}
export async function cleanTemp() {
  if (!(await ask("Limpiar temporales", "Se borran los archivos temporales y las cachés de shaders que no estén en uso. Tus archivos personales no se tocan.", "Limpiar"))) return;
  const res = await call<{ files: number; mb: number } | null>("cleanTemp");
  if (res) toast(`Se borraron ${res.files} archivos y se liberaron ${res.mb} MB.`);
}

// ── Controladores y Windows ─────────────────────────────────────────────────
export async function downloadAsus() { const path = await chooseFolder(); if (path) report(await call<Outcome>("downloadAsus", { ids: ids("asus"), path }), "Controladores descargados."); }
export async function applyUpdates(install: boolean) {
  if (!(await ask(install ? "Instalar controladores" : "Descargar controladores", `Windows Update procesa ${sets.updates.size} controladores y acepta sus licencias.`))) return;
  report(await call<Outcome>("applyUpdates", { ids: ids("updates"), install }), "Controladores procesados.");
  sets.updates.clear();
  await discover("updates");
}
export async function exportDrivers() { const path = await chooseFolder(); if (path) report(await call<Outcome>("exportDrivers", { path }), "Copia de controladores lista."); }
export async function importDrivers() {
  const path = await chooseFolder();
  if (path && (await ask("Instalar desde carpeta", `Se agregan los controladores de ${path} y se aplican los compatibles.`, "Instalar"))) report(await call<Outcome>("importDrivers", { path }), "Controladores procesados.");
}
export async function restorePoint() { if (await ask("Crear punto de restauración", "Te permite volver Windows a como está ahora.", "Crear punto")) { await call("restorePoint"); toast("Punto de restauración creado."); } }
export async function debloat(undo: boolean) {
  const names = (state.local?.debloat ?? []).filter(i => sets.debloat.has(i.id)).map(i => i.label);
  if (!(await ask(undo ? "Deshacer ajustes" : "Aplicar ajustes", names.join("\n"), undo ? "Deshacer" : "Aplicar"))) return;
  report(await call<Outcome>("debloat", { ids: ids("debloat"), undo }), undo ? "Ajustes deshechos." : "Ajustes aplicados. Reiniciá para completar todos.");
  await discover("local");
}
export async function removeApps() {
  const names = (state.local?.inbox ?? []).filter(i => sets.inbox.has(i.id)).map(i => i.label);
  if (!(await ask("Desinstalar aplicaciones", `Se quitan de tu cuenta:\n\n${names.join("\n")}`, "Desinstalar", true))) return;
  report(await call<Outcome>("removeApps", { ids: ids("inbox") }), "Aplicaciones quitadas.");
  sets.inbox.clear();
  await discover("inbox");
}
export async function tweaks(undo: boolean) {
  const names = (state.local?.tweaks ?? []).filter(i => sets.tweaks.has(i.id)).map(i => i.label);
  if (!(await ask(undo ? "Deshacer ajustes" : "Aplicar ajustes", names.join("\n")))) return;
  report(await call<Outcome>("tweaks", { ids: ids("tweaks"), undo }), "Listo. Volvé a iniciar sesión para ver los cambios del Explorador.");
  await discover("local");
}

// ── Asistente ───────────────────────────────────────────────────────────────
export async function choosePlanDest() { const dest = await chooseFolder(state.planDest || undefined); if (dest) { state.planDest = dest; state.planDraft.usbSavedPath = ""; } render(); }
export async function savePlan() {
  const dest = state.planDest || (await chooseFolder());
  if (!dest) return;
  const installed = Object.entries(state.versions ?? {}).filter(([, v]) => v.installed).map(([id]) => id);
  const plan = {
    version: 1, createdAt: new Date().toISOString(), sourceBoard: state.hardware?.board || "", sourceOs: state.hardware?.os || "", machineGuid: state.wizard?.currentGuid || "",
    backupManifest: state.snapshot ? state.snapshot.root + "\\respaldo.json" : null, driversDir: null, debloatPreset: state.planDraft.debloatPreset,
    debloatIds: state.planDraft.debloatPreset === "custom" ? ids("debloat") : [], selectedApps: state.easyChoice?.appsSeeded ? installed.filter(id => sets.apps.has(id)) : installed,
    installGamingRuntimes: state.planDraft.installGamingRuntimes, folderBase: state.folderPath || state.local?.folderSummary?.primarySeparateDrive || null,
    userFolders: Object.fromEntries((state.local?.folders ?? []).map(f => [f.key, f.current])), completedPostSteps: [], sheet: state.sheet && { ...state.sheet, qr: null },
  };
  const res = await call<{ path: string } | null>("savePlanToUsb", { path: dest, copyExe: state.planDraft.copyExe, plan });
  if (res) { state.planDraft.usbSavedPath = res.path; toast(`Plan guardado en ${dest}`); await discover("wizard", "wizardStatus"); }
  render();
}
export async function findBackup() {
  const manifest = state.wizard?.plan?.backupManifest;
  const paths = manifest ? [manifest, ..."DEFGHIJKLMNOPQRSTUVWXYZ".split("").map(l => l + manifest.slice(1))] : [];
  for (const path of paths) try { state.snapshot = await call<Snapshot>("loadSnapshot", { path }); break; } catch { /* prueba la letra siguiente */ }
  if (!state.snapshot) {
    const dir = await chooseFolder();
    if (!dir) return;
    state.snapshot = await call<Snapshot>("loadSnapshot", { path: dir });
  }
  easy().postSeeded = false;
  render();
}
export async function rebootBios() {
  if (!(await ask("Reiniciar en la BIOS", "La PC se reinicia en 5 segundos y entra a la configuración UEFI.\n\nGuardá lo que tengas abierto y dejá el pendrive conectado. En la BIOS buscá «Boot Override» o «Boot Menu» y elegí el USB.", "Reiniciar", true))) return;
  await call("rebootFirmware");
  toast("Reiniciando en 5 segundos…");
}
export function easyBack() {
  const c = easy();
  if (state.easyStep === 1 && c.usbStage !== "os") c.usbStage = c.usbStage === "drive" ? "custom" : "os";
  else if (state.easyStep === 2 && c.backupStage !== "pick") c.backupStage = "pick";
  else return goStep(state.easyStep - 1);
  render();
}
export async function easyNext() {
  const c = easy();
  if (state.easyStep === 1) {
    if (c.usbStage === "sheet") { c.usbStage = "os"; return render(); }
    if (c.usbStage === "auto") return runAuto();
    if (c.usbStage === "custom") { c.usbStage = "drive"; await discover("usbDrives"); return; }
    if (c.usbStage === "drive") { state.usbCreated = false; await createUsb(); if (state.usbCreated) { c.usbStage = "os"; c.os = "have"; goStep(2); } return; }
    if (c.os === "have") return goStep(2);
    if (c.os === "other") return jumpAdvanced("usb");
    if (state.iso) { c.usbStage = "custom"; run(() => discover("usbDrives")); return render(); }
    const found = !state.isoWatch && (await call<Iso | null>("findIso", { os: easy().os }).catch(() => null));
    if (found) { toast(`Ya tenías una ISO en Descargas: ${found.name}. Revisándola…`); state.iso = await call<Iso>("inspectIso", { path: found.path }); return render(); }
    await call("open", { link: c.os === "win10" ? "winver" : "windows11", id: "win10" });
    watchIso(true);
    return render();
  }
  if (state.easyStep === 2) {
    if (c.backupStage === "pick") {
      if (c.backup !== "make") return goStep(3);
      c.backupStage = "items";
      if (!state.backupPath && state.hardware?.suggestedBackup) state.backupPath = state.hardware.suggestedBackup;
      return render();
    }
    const before = state.snapshot;
    await backup();
    if (state.snapshot && state.snapshot !== before) { c.backupStage = "pick"; c.backup = "done"; goStep(3); }
    return;
  }
  if (state.easyStep === 3) {
    if (!(state.planDraft.usbSavedPath || (!state.usbCreated && state.wizard?.planPath))) { await savePlan(); if (!state.planDraft.usbSavedPath) return; }
    return goStep(4);
  }
  if (state.easyStep === 4) return goStep(5);
  const preset = state.wizard?.plan?.debloatPreset || state.planDraft.debloatPreset;
  const appIds = postApps().map(a => a.id).filter(id => sets.postApps.has(id));
  const targets = (state.snapshot?.targets ?? []).filter(t => sets.restore.has(t.id) && t.path);
  const tasks: [string, () => Promise<void>][] = [];
  if (c.post.has("debloat") && isAdmin() && preset !== "none") tasks.push(["Optimizar Windows", async () => report(await call<Outcome>("debloat", { ids: postRules(preset).map(r => r.id), undo: false }), "Windows optimizado.")]);
  if (c.post.has("restore") && targets.length) tasks.push([`Restaurar ${targets.length} elementos del respaldo`, async () => report(await call<Outcome>("restore", { ids: targets.map(t => t.id), paths: Object.fromEntries(targets.map(t => [t.id, t.path])), replace: false }), "Respaldo restaurado.")]);
  if (c.post.has("apps") && appIds.length) tasks.push([`Bajar e instalar ${appIds.length} programas`, async () => report(await call<Outcome>("packages", { ids: appIds, path: null, install: true }), "Programas reinstalados.")]);
  if (c.post.has("runtimes")) tasks.push(["Instalar las librerías para juegos", async () => report(await call<Outcome>("installRuntimes", { ids: (state.local?.runtimes ?? []).filter(r => r.gamingPack).map(r => r.id) }), "Librerías instaladas.")]);
  if (!tasks.length) return toast("Marcá al menos una tarea.", "err");
  if (!(await ask("Dejar el Windows listo", "En este orden:\n\n" + tasks.map((t, i) => `${i + 1}. ${t[0]}`).join("\n"), "Empezar"))) return;
  for (const [, task] of tasks) await task();
  await discover("local");
  await discover("versions");
}
export async function selfUpdate() {
  const info = state.selfUpdate;
  if (!info?.available || !(await ask("Actualizar LapiFormateo", `Se descarga la ${info.latest} desde GitHub y el programa se reinicia solo.`, "Actualizar"))) return;
  await call("applySelfUpdate", { url: info.url, version: info.latest });
  toast("Actualización descargada. Reiniciando…");
}
export async function copyLogs() { await call("copy", { text: state.logs.join("\n") }); toast("Registro copiado."); }

export function start() {
  onMessage.handler = m => {
    if (m.kind === "notice") return toast(m.message);
    if (m.kind === "job") { state.busy = true; state.job = m.title + "…"; }
    if (m.kind === "jobDone") { state.busy = false; state.job = null; if (m.canceled) toast("Se detuvieron los pasos que faltaban."); }
    if (m.kind === "log") { state.logs.push(m.message); if (state.job && m.message.length <= 150) state.job = m.message; }
    render();
  };
  setTheme(localStorage.getItem("theme") === "light" ? "light" : "dark");
  scan();
}
