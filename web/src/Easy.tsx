import {
  AppWindow, ArrowLeft, ClipboardList, ArrowRight, BookOpen, BrushCleaning, Check, CircleSlash, Disc3, Download, FolderPlus, Gamepad2, Info, LoaderCircle, Lock, MonitorCog, MousePointerClick, Power, RefreshCw, RotateCcw, Save, Settings2,
  ShieldCheck, ShieldOff, Sparkles, Trash2, TriangleAlert, Usb, WandSparkles, UserRound, type LucideIcon,
} from "lucide-react";
import { useEffect, type ReactNode } from "react";
import {
  addBackup, chooseIso, chooseOs, choosePath, choosePlanDest, choosePlanPreset, discover, easyBack, easyNext, easyPick, findBackup, goStep, jumpAdvanced, loadSheet, openEsu, postApps, postRules, presetBackup, rebootBios, relaunchAdmin, rulesFor, run, savePlan, seedHardware, setUnattend,
} from "./actions";
import { backupIcons, osIcon, programIcon } from "./icons";
import { cn, num, plural } from "./kit/lib";
import { Button, Field, Input } from "./kit/ui";
import { AdminNotice, Chips, Choice, Link, Mark, Note, PathBox, PickGroups } from "./parts";
import { DiskTable, missingAfterFormat, Qr, Requirements, Warnings } from "./Sheet";
import { call, easy, gb, isAdmin, patch, render, sets, state, type EasyChoice, type UnattendKey } from "./store";

const STEPS = ["Sistema y USB", "Respaldo", "Plan al USB", "Arrancar del USB", "Dejarlo listo"];
export const PRESET_LABEL: Record<string, string> = { recommended: "Recomendado", gaming: "Juegos", privacy: "Privacidad", custom: "Personalizado", none: "Sin cambios" };
export const UNATTEND: [UnattendKey, LucideIcon, string, string][] = [
  ["bypassRequirements", ShieldOff, "Saltar requisitos de hardware", "Instala aunque la PC no tenga TPM 2.0 o Secure Boot. Desmarcalo para poder usar el instalador clásico."],
  ["bypassMicrosoftAccount", UserRound, "Usar cuenta local", "Sin pedir cuenta de Microsoft ni internet durante la instalación."],
  ["skipPrivacy", Lock, "Saltear preguntas de privacidad", "Responde que no a ubicación, diagnóstico y anuncios."],
  ["disableTelemetry", ShieldCheck, "Desactivar telemetría", "Windows deja de mandar datos de uso a Microsoft."],
  ["disableAiBloat", Sparkles, "Quitar Copilot, Recall y Widgets", "Saca las funciones de IA y el panel de noticias."],
  ["removeBloatApps", Trash2, "Quitar apps preinstaladas", "Candy Crush, noticias, clima, Solitario y similares."],
  ["gamingPerformance", Gamepad2, "Ajustes para juegos", "Máximo rendimiento, sin Game DVR y con menos procesos de fondo."],
  ["classicExplorer", MousePointerClick, "Clic derecho clásico", "Vuelve el menú completo de Windows 10."],
  ["copyAppToUsb", Save, "Copiar LapiFormateo al USB", "Para tenerlo a mano en el Windows nuevo."],
];
const BIOS: Record<string, [string, string]> = { ASUS: ["F8", "Supr o F2"], MSI: ["F11", "Supr"], Gigabyte: ["F12", "Supr"], ASRock: ["F11", "F2 o Supr"], Lenovo: ["F12", "F2 o Fn + F2"], HP: ["F9", "F10 o Esc"], Dell: ["F12", "F2"], Acer: ["F12", "F2"] };
const BRANDS: [RegExp, string][] = [[/asus/, "ASUS"], [/msi|micro-star/, "MSI"], [/gigabyte|aorus/, "Gigabyte"], [/asrock/, "ASRock"], [/lenovo/, "Lenovo"], [/\bhp\b|hewlett/, "HP"], [/dell|alienware/, "Dell"], [/acer/, "Acer"]];
const brand = () => state.biosBrand ?? BRANDS.find(([re]) => re.test(`${state.hardware?.manufacturer ?? ""} ${state.hardware?.board ?? ""}`.toLowerCase()))?.[1] ?? "ASUS";
const Os = ({ id }: { id: string }) => <span className="contents" dangerouslySetInnerHTML={{ __html: osIcon(id) }} />;
const set = (values: Partial<EasyChoice>) => { Object.assign(easy(), values); render(); };

type Step = { title: string; lead: ReactNode; body: ReactNode; next?: string; icon?: LucideIcon; disabled?: boolean; skip?: ReactNode };

/** Las dos que se preguntan aparte, con sus propias opciones. */
const OPTIONS = UNATTEND.filter(([k]) => k !== "bypassRequirements" && k !== "bypassMicrosoftAccount");

function AccountPick() {
  const u = state.unattend;
  return <>
    <h2 className="mt-2 text-[15px] font-semibold">¿Con qué cuenta vas a entrar?</h2>
    <div role="radiogroup" className="grid gap-2.5 md:grid-cols-2">
      <Choice on={u.bypassMicrosoftAccount} icon={<UserRound />} title="Cuenta local" text="Sin internet ni correo. Después podés sumar tu cuenta de Microsoft desde Configuración." onClick={() => setUnattend("bypassMicrosoftAccount", true)} />
      <Choice on={!u.bypassMicrosoftAccount} icon={<Lock />} title="Mi cuenta de Microsoft" text="La pide Windows al instalar. Hace falta internet, el correo y la contraseña." onClick={() => setUnattend("bypassMicrosoftAccount", false)} />
    </div>
    {u.bypassMicrosoftAccount && <Field label="Nombre del usuario local (opcional)"><Input className="max-w-sm" maxLength={20} value={u.localUser} onChange={e => { u.localUser = e.target.value; render(); }} /></Field>}
  </>;
}

function HardwarePick({ c }: { c: EasyChoice }) {
  const sheet = state.sheet, u = state.unattend;
  const target = (t: "this" | "other") => { c.target = t; seedHardware(); };
  return <>
    <h2 className="text-[15px] font-semibold">¿En qué PC lo vas a instalar?</h2>
    <div role="radiogroup" className="grid gap-2.5 md:grid-cols-2">
      <Choice on={c.target === "this"} icon={<MonitorCog />} title="En esta PC" text="El programa revisa si cumple los requisitos de Windows 11." onClick={() => target("this")} />
      <Choice on={c.target === "other"} icon={<AppWindow />} title="En otra PC, o no estoy seguro" text="El pendrive queda preparado para PCs que no cumplen los requisitos." onClick={() => target("other")} />
    </div>
    {c.os !== "win10" && <div className="grid gap-3 rounded-xl border p-4">
      {c.target === "this" && (sheet ? <><p className="text-[13.5px] font-medium">{sheet.win11 ? "Esta PC cumple los requisitos. No hace falta saltear nada." : sheet.win11 === false ? "Esta PC no cumple todos los requisitos de Windows 11." : "No pude confirmar todos los requisitos de esta PC."}</p><Requirements sheet={sheet} /></> : <Note icon={state.errors.sheet ? TriangleAlert : LoaderCircle}>{state.errors.sheet ? "No se pudo revisar la PC. Dejo activado el salto de requisitos." : "Revisando los requisitos…"}</Note>)}
      <label className="flex cursor-pointer items-start gap-3 text-[13.5px]"><input type="checkbox" className="mt-0.5 size-4 shrink-0" checked={u.bypassRequirements} onChange={e => setUnattend("bypassRequirements", e.target.checked)} /><span><span className="font-medium">Saltar los requisitos de hardware</span><span className="mt-0.5 block text-[13px] text-muted">{u.bypassRequirements ? "Usa el instalador nuevo. Microsoft no garantiza las actualizaciones en PCs que no cumplen." : "Así también aparece el instalador clásico, el que explica la guía."}</span></span></label>
    </div>}
    {c.target === "other" && <Note icon={Info}>Los datos de discos y el respaldo son de esta PC. Para los de la otra, abrí LapiFormateo en ella antes de formatear.</Note>}
  </>;
}

const DrivePick = () => { const drives = state.usbDrives ?? []; return drives.length ? <div role="radiogroup" className="grid gap-2.5">{drives.map(d => <Choice key={d.number} on={state.usbDisk === d.number} icon={<Usb />} title={d.friendlyName || `Pendrive ${d.number}`} text={<>{gb(d.size)}, {d.letters?.length ? d.letters.join(", ") : "sin letra"}{d.size < 7.5 * 1073741824 && <span className="text-warn"> (muy chico)</span>}</>} onClick={() => patch({ usbDisk: d.number })} />)}</div>
  : <div className="rounded-xl border border-dashed border-line-strong p-8 text-center"><Usb className="mx-auto mb-2 size-7 text-subtle" /><p className="font-medium">No hay ningún pendrive conectado</p><p className="mt-1 text-[13px] text-muted">Conectalo y buscá de nuevo.</p></div>; };

function BackupPick() {
  const items = (state.local?.backup ?? []).filter(i => i.present);
  return items.length ? <PickGroups items={items.map(i => ({ id: i.id, title: i.label, group: i.group, mark: <Mark art={backupIcons[i.id]} />, sub: <>{!i.onSystemDrive && i.drive && <span className="text-ok">A salvo en {i.drive}. </span>}{i.running?.length > 0 && <span className="text-warn">Cerrá {i.running.join(", ")}. </span>}<span className="break-all">{i.path}</span></> }))} isOn={id => sets.backup.has(id)} onPick={(ids, on) => easyPick("backup", ids, on)} /> : <Note icon={LoaderCircle}>Buscando tus datos…</Note>;
}

function stepAuto(): Step {
  const drive = state.usbDrives?.find(d => d.number === state.usbDisk);
  const open = [...new Set((state.local?.backup ?? []).filter(i => sets.backup.has(i.id)).flatMap(i => i.running))];
  return {
    title: "Modo automático", lead: "Para formatear esta misma PC. Elegís el pendrive, dónde va el respaldo y la cuenta. El resto se hace solo, con lo recomendado.", next: "Preparar todo", icon: WandSparkles,
    disabled: !isAdmin() || !state.iso || !drive || drive.size < 7.5 * 1073741824 || !state.backupPath || !sets.backup.size || !state.sheet || !state.versions,
    body: <>
      <AdminNotice>Para armar el pendrive hacen falta permisos de administrador.</AdminNotice>
      <ol className="grid list-decimal gap-1.5 rounded-xl bg-raised p-4 pl-9 text-[13.5px] leading-relaxed marker:text-subtle">
        <li>Arma el pendrive con {state.iso ? state.iso.name : "la imagen de Windows"}{state.sheet?.win11 ? "" : " y saltea los requisitos de hardware"}.</li>
        <li>Guarda y comprueba {plural(sets.backup.size, "elemento", "elementos")} de {state.local?.folderSummary?.systemDrive ?? "C:\\"} en el respaldo, sin contar la imagen de Windows.</li>
        <li>Anota tus discos y deja el plan, la guía y LapiFormateo en el pendrive.</li>
        <li>Te muestra los códigos QR y cómo reiniciar.</li>
      </ol>
      <Note icon={ShieldCheck}>No borra tu Windows. Esa parte la hacés vos en el instalador, con la lista de particiones a la vista.</Note>
      <h2 className="mt-2 text-[15px] font-semibold">Pendrive (se borra entero)</h2>
      <DrivePick />
      <Note icon={RefreshCw}><Link onClick={() => run(() => discover("usbDrives"))}>Buscar pendrives de nuevo</Link></Note>
      <PathBox title="Guardar el respaldo en" path={state.backupPath} hint="Elegí una carpeta en otro disco" action={<Button size="sm" onClick={() => run(() => choosePath("backupPath"))}>{state.backupPath ? "Cambiar" : "Elegir"}</Button>} />
      <details className="rounded-xl border p-4"><summary className="text-[13.5px] font-medium">Ver o cambiar qué se guarda: {plural(sets.backup.size, "elemento", "elementos")}</summary><div className="mt-4"><BackupPick /></div></details>
      {open.length > 0 && <Note icon={TriangleAlert}>Cerrá antes: {open.join(", ")}. Si quedan abiertos, algunos archivos pueden no copiarse.</Note>}
      <AccountPick />
      {state.errors.sheet ? <Note icon={TriangleAlert}>No se pudieron leer los discos. <Link onClick={() => run(loadSheet)}>Probar de nuevo</Link></Note> : !state.sheet && <Note icon={LoaderCircle}>Leyendo tus discos…</Note>}
    </>,
  };
}

function stepSheet(): Step {
  const sheet = state.sheet;
  return {
    title: "Datos de esta PC", lead: "Lo que conviene tener anotado antes de formatear. No hace falta copiarlo a mano.", next: "Listo", icon: Check, disabled: !sheet,
    body: sheet ? <>
      <DiskTable sheet={sheet} />
      <Warnings list={sheet.warnings} />
      <div className="grid gap-3 rounded-xl border p-4"><p className="text-[13.5px] font-medium">{sheet.pc}, {sheet.os}{sheet.activated !== null && (sheet.activated ? ", activado" : ", sin activar")}</p><Requirements sheet={sheet} /></div>
      <Note icon={Save}>Se guarda en el pendrive junto con el plan, y en el paso 4 aparece un QR para llevarlo en el celular. No incluye contraseñas ni claves.</Note>
    </> : <Note icon={state.errors.sheet ? TriangleAlert : LoaderCircle}>{state.errors.sheet ?? "Leyendo discos y particiones…"}</Note>,
  };
}

function stepUsb(c: EasyChoice): Step {
  const iso = state.iso;
  if (c.usbStage === "auto") return stepAuto();
  if (c.usbStage === "sheet") return stepSheet();
  if (c.usbStage === "custom") {
    const all = OPTIONS.every(([k]) => state.unattend[k]);
    return {
      title: "Elegí cómo se instala", lead: "Se graba en el USB y se aplica solo durante la instalación.",
      body: <>
        <HardwarePick c={c} />
        <AccountPick />
        <div className="mt-2 flex items-baseline justify-between text-[13px] text-muted"><h2 className="text-[15px] font-semibold text-fg">Ajustes</h2><Link onClick={() => { for (const [k] of OPTIONS) state.unattend[k] = !all; render(); }}>{all ? "Windows original" : "Marcar todo"}</Link></div>
        <div className="grid gap-2.5 md:grid-cols-2">{OPTIONS.map(([k, Icon, t, d]) => <Choice key={k} multi on={state.unattend[k]} icon={<Icon />} title={t} text={d} onClick={() => setUnattend(k, !state.unattend[k])} />)}</div>
        {c.os === "win10" && state.unattend.disableTelemetry && <Note icon={TriangleAlert}>Con la telemetría desactivada, Windows 10 puede no ofrecerte las actualizaciones extendidas. Si las querés, dejala sin marcar.</Note>}
      </>,
    };
  }
  if (c.usbStage === "drive") {
    const drives = state.usbDrives ?? [];
    return {
      title: "Elegí el pendrive", lead: "Se borra todo lo que tenga. Usá uno de 8 GB o más.", next: "Borrar y crear el USB", icon: Usb, disabled: !drives.some(d => d.number === state.usbDisk),
      body: <>
        <DrivePick />
        <Note icon={Disc3}>ISO: {iso?.name ?? "sin elegir"}. <Link onClick={() => run(() => discover("usbDrives"))}>Buscar pendrives de nuevo</Link></Note>
      </>,
    };
  }
  const pick = (os: string, icon: ReactNode, title: string, text: string) => <Choice on={c.os === os} icon={icon} title={title} text={text} onClick={() => chooseOs(os)} />;
  const windows = c.os === "win11" || c.os === "win10";
  const [next, icon]: [string, LucideIcon] = c.os === "other" ? ["Abrir el creador avanzado", ArrowRight] : c.os === "have" || iso ? ["Siguiente", ArrowRight] : [state.isoWatch ? "Abrir la página otra vez" : "Bajar de Microsoft", Download];
  return {
    title: "¿Qué querés instalar?", lead: "Primero elegí el sistema. Después armamos el pendrive.", next, icon,
    body: <>
      <div className="flex items-center gap-3.5 rounded-xl border border-primary/40 bg-primary/8 p-4"><ClipboardList className="size-5.5 shrink-0 text-accent" /><div className="flex-1"><p className="text-[14.5px] font-semibold">{state.sheet ? "Datos de esta PC anotados" : "Anotar los datos de esta PC (recomendado)"}</p><p className="mt-0.5 text-[13px] text-muted">{state.sheet ? "Discos, particiones y requisitos. Se guardan en el pendrive con el plan." : "Discos, particiones y requisitos, para saber qué se borra y qué no cuando estés en el instalador."}</p></div><Button onClick={() => { set({ usbStage: "sheet" }); if (!state.sheet) run(loadSheet); }}>{state.sheet ? "Ver" : "Anotar"}</Button></div>
      <div role="radiogroup" className="grid gap-2.5 md:grid-cols-2">{pick("win11", <Os id="win11" />, "Windows 11", "El actual. Recomendado.")}{pick("win10", <Os id="win10" />, "Windows 10", "Con actualizaciones de seguridad hasta octubre de 2027.")}{pick("other", <MonitorCog />, "Linux u otro sistema", "Ubuntu, Mint, Batocera y Windows viejos.")}{pick("have", <Check />, "Ya tengo el USB armado", "Saltar este paso.")}</div>
      {windows && <div className="flex items-center gap-3.5 rounded-xl bg-raised px-4 py-3.5">{iso ? <Check className="size-5 text-ok" /> : state.isoWatch ? <LoaderCircle className="size-5 animate-spin text-accent" /> : <Download className="size-5 text-accent" />}<div className="min-w-0 flex-1"><div className="text-[13.5px] font-medium">{iso ? "ISO lista" : state.isoWatch ? "Esperando la descarga…" : "Falta la imagen de Windows"}</div><p className="truncate text-[12.5px] text-muted">{iso ? `${iso.name}, ${gb(iso.size)}` : state.isoWatch ? "Elegí idioma y 64 bits. Cuando termine de bajar, la detecto sola." : "Se baja de la página oficial de Microsoft, unos 6 GB."}</p></div><Link onClick={() => run(chooseIso)}>{iso ? "Cambiar" : "Ya la tengo"}</Link></div>}
      {windows && iso && <Note icon={WandSparkles}>¿Preferís que lo haga todo de corrido? <Link onClick={() => { c.target = "this"; set({ usbStage: "auto" }); if (!sets.backup.size) presetBackup("safe"); run(loadSheet); run(() => discover("usbDrives")); }}>Usar el modo automático</Link></Note>}
      {c.os === "win10" && <Note icon={Info}>El soporte normal de Windows 10 terminó en octubre de 2025. Microsoft da actualizaciones de seguridad hasta el 12 de octubre de 2027 a quien se inscribe con su cuenta: es gratis sincronizando la configuración. En el último paso te llevo a la pantalla para anotarte.</Note>}
    </>,
  };
}

function stepBackup(c: EasyChoice): Step {
  const items = (state.local?.backup ?? []).filter(i => i.present);
  const sum = state.local?.folderSummary, sys = sum?.systemDrive ?? "C:\\";
  if (c.backupStage === "items") {
    const n = sets.backup.size;
    return {
      title: "Marcá lo que querés guardar", lead: `Lo que está en ${sys} se borra al formatear. Lo que está en otro disco queda a salvo.`, next: `Guardar ${plural(n, "elemento", "elementos")}`, icon: Save, disabled: !n || !state.backupPath,
      body: <>
        <PathBox title="Guardar en" path={state.backupPath} hint="Elegí una carpeta en otro disco" action={<Button size="sm" onClick={() => run(() => choosePath("backupPath"))}>{state.backupPath ? "Cambiar" : "Elegir"}</Button>} />
        <Chips items={[["safe", `Todo lo de ${sys}`], ["essential", "Navegadores e IA"], ["gaming", "Juegos y periféricos"], ["dev", "Desarrollo"], ["none", "Nada"]].map(([id, label]) => ({ id, label }))} onChange={presetBackup} />
        <BackupPick />
        <Note icon={FolderPlus}>¿Falta algo? <Link onClick={() => run(() => addBackup(true))}>Agregar una carpeta</Link> o <Link onClick={() => run(() => addBackup(false))}>un archivo</Link>.</Note>
      </>,
    };
  }
  const pick = (backup: string, Icon: LucideIcon, title: string, text: string) => <Choice on={c.backup === backup} icon={<Icon />} title={title} text={text} onClick={() => set({ backup })} />;
  return {
    title: "Guardá tus cosas antes de borrar", lead: `Encontramos ${plural(items.length, "lugar", "lugares")} con datos: navegadores, chats, juegos, configuraciones y carpetas personales.`,
    body: <>
      <div role="radiogroup" className="grid gap-2.5">{pick("make", Save, "Elegir qué guardar", "Te muestro todo lo que encontré y marcás lo que quieras.")}{pick("done", Check, "Ya hice el respaldo", state.snapshot ? `Tenés uno con ${num(state.snapshot.files)} archivos.` : "Lo hiciste antes o por tu cuenta.")}{pick("skip", CircleSlash, "No necesito respaldo", `Lo que esté en ${sys} se pierde.`)}</div>
      {sum && <Note icon={Info}>{sum.layout === "all_separate" ? "Tus carpetas personales ya están en otro disco, quedan a salvo." : `${plural(sum.systemCount, "carpeta personal sigue", "carpetas personales siguen")} en ${sys}.`}</Note>}
    </>,
  };
}

const PRESET_TEXT: [string, LucideIcon, string][] = [["recommended", Check, "Saca telemetría, publicidad y apps de relleno."], ["gaming", Gamepad2, "Lo recomendado más rendimiento para juegos."], ["privacy", Lock, "Bloquea rastreo, telemetría y Copilot."], ["custom", Settings2, "Elegís cada ajuste, uno por uno."], ["none", CircleSlash, "Windows queda como viene."]];
const installedApps = () => (state.local?.apps ?? []).filter(a => state.versions?.[a.id]?.installed);
const defaultDest = () => { const usb = state.usbDrives?.find(d => d.letters?.length); return usb ? usb.letters![0].replace(/[:\\]+$/, "") + ":\\LapiFormateo" : ""; };
function stepPlan(): Step {
  const preset = state.planDraft.debloatPreset, saved = savedPlan();
  const rules = state.local?.debloat ?? [], included = new Set(rulesFor(preset).map(r => r.id)), apps = installedApps();
  return {
    title: "Armá el plan para después", lead: "Se guarda en el pendrive junto con LapiFormateo. En el Windows nuevo lo abrís y hace todo esto.",
    next: saved ? "Siguiente" : "Guardar el plan", icon: saved ? ArrowRight : Save, skip: !saved && <Button variant="ghost" size="lg" onClick={() => goStep(4)}>Saltar</Button>,
    body: <>
      <h2 className="text-[15px] font-semibold">¿Cómo querés que quede Windows?</h2>
      <div role="radiogroup" className="grid gap-2.5 md:grid-cols-2">{PRESET_TEXT.map(([id, Icon, text]) => <Choice key={id} on={preset === id} icon={<Icon />} title={PRESET_LABEL[id]} text={text} onClick={() => choosePlanPreset(id)} />)}</div>
      {preset !== "none" && rules.length > 0 && <details className="rounded-xl border p-4" open={preset === "custom" || undefined}><summary className="text-[13.5px] font-medium">Ver los ajustes: {included.size} de {rules.length} <span className="text-muted">(tocá cualquiera para cambiarlo)</span></summary><div className="mt-4"><PickGroups items={rules.map(r => ({ id: r.id, title: r.label, sub: r.description, group: r.group, mark: null }))} isOn={id => included.has(id)} onPick={(ids, on) => easyPick("debloat", ids, on)} /></div></details>}
      <Choice multi on={state.planDraft.installGamingRuntimes} icon={<Gamepad2 />} title="Instalar las librerías para juegos" text="DirectX, Visual C++ y .NET." onClick={() => { state.planDraft.installGamingRuntimes = !state.planDraft.installGamingRuntimes; state.planDraft.usbSavedPath = ""; render(); }} />
      <h2 className="mt-2 text-[15px] font-semibold">¿Qué programas reinstalar?</h2>
      {apps.length ? <PickGroups items={apps.map(a => ({ id: a.id, title: a.name, group: a.category || a.group || "Programas", mark: <Mark art={programIcon(a.id)} icon={AppWindow} />, sub: a.source === "Official" ? "Sitio oficial" : /store/i.test(a.source) ? "Microsoft Store" : a.source === "Web" ? "App web" : a.source }))} isOn={id => sets.apps.has(id)} onPick={(ids, on) => easyPick("apps", ids, on)} /> : <Note icon={AppWindow}>{state.versions ? "No encontramos programas del catálogo en esta PC." : "Buscando tus programas…"}</Note>}
      <PathBox title="Guardar el plan en" icon={Usb} path={state.planDest} hint="Conectá el USB o elegí una carpeta" action={<Button size="sm" onClick={() => run(choosePlanDest)}>{state.planDest ? "Cambiar" : "Elegir"}</Button>} />
      {saved && <Note icon={Check}>Plan guardado en {saved}. <Link onClick={() => run(savePlan)}>Guardar de nuevo</Link></Note>}
    </>,
  };
}

function stepBoot(): Step {
  const current = brand(), [boot, bios] = BIOS[current], sheet = state.sheet;
  return {
    title: "Reiniciá y arrancá desde el USB", lead: "Llevate la guía y la lista de discos en el celular, y después reiniciá con el pendrive conectado.",
    body: <>
      {state.backupIssues > 0 && <Warnings list={[`${plural(state.backupIssues, "archivo no se pudo guardar", "archivos no se pudieron guardar")} en el respaldo. Revisalos en Actividad antes de borrar nada.`]} />}
      <div className="grid gap-3 md:grid-cols-2">
        <div className="flex gap-4 rounded-xl border p-4">{state.guide?.svg && <Qr svg={state.guide.svg} label="QR de la guía" />}<div className="flex flex-col items-start"><p className="text-[13.5px] font-medium">1. Guía en el celular</p><p className="mt-1 text-[13px] text-muted">Escaneala antes de reiniciar. Explica cada pantalla del instalador.</p><Button className="mt-auto" size="sm" icon={<BookOpen />} onClick={() => run(() => call("openGuide"))}>Abrir acá</Button></div></div>
        <div className="flex gap-4 rounded-xl border p-4">{sheet?.qr && <Qr svg={sheet.qr} label="QR con tus discos" />}<div className="flex flex-col items-start"><p className="text-[13.5px] font-medium">2. Tus discos</p><p className="mt-1 text-[13px] text-muted">{sheet ? "El código trae la lista de abajo como texto. También sirve sacarle una foto." : "Todavía no anotaste qué particiones se borran y cuáles no."}</p>{!sheet && <Button className="mt-auto" size="sm" icon={<ClipboardList />} onClick={() => run(async () => { await loadSheet(); if (state.planDest) await savePlan(); })}>Anotar ahora</Button>}</div></div>
      </div>
      <Note icon={Info}>¿Sin celular? La guía y la lista quedan en la carpeta LapiFormateo del pendrive, para imprimirlas o verlas en otra compu antes de reiniciar.</Note>
      {sheet && <><DiskTable sheet={sheet} /><Warnings list={sheet.warnings} /></>}
      <div className="flex items-center gap-5 rounded-xl bg-raised p-5"><kbd className="grid h-16 min-w-20 place-items-center rounded-xl border-b-4 border-primary bg-surface px-4 font-display text-2xl font-semibold">{boot}</kbd><div><p className="text-[14.5px] font-medium">Apretala varias veces apenas aparezca el logo. En la lista, elegí «UEFI: tu pendrive».</p><p className="mt-1 text-[13px] text-muted">Si no aparece, entrá a la BIOS con {bios}.</p></div></div>
      <Chips value={current} items={Object.keys(BIOS).map(b => ({ id: b, label: b }))} onChange={b => patch({ biosBrand: b })} />
      <ol className="grid list-decimal gap-2 pl-5 text-[14px] leading-relaxed marker:text-subtle"><li>En el instalador, borrá <strong className="font-semibold">solo las particiones de Windows</strong>. Los números cambian después de cada borrado: guiate por el nombre y el tamaño.</li><li>Cuando arranque el Windows nuevo, abrí <strong className="font-semibold">LapiFormateo.exe</strong> desde el pendrive.</li><li>Se abre solo en el último paso para terminar de dejar todo listo.</li></ol>
      <div className="grid gap-3 md:grid-cols-2">
        {state.firmware?.uefi && <div className="flex flex-col items-start gap-3 rounded-xl border p-4"><div><p className="text-[13.5px] font-medium">¿No llegás a apretar la tecla?</p><p className="mt-1 text-[13px] text-muted">Te llevo directo a la BIOS. Ahí elegí el pendrive en «Boot Override» o «Boot Menu».</p></div><Button className="mt-auto" icon={<Power />} onClick={() => run(rebootBios)}>Reiniciar en la BIOS</Button></div>}
      </div>
    </>,
  };
}

function stepPost(c: EasyChoice): Step {
  const preset = state.wizard?.plan?.debloatPreset || state.planDraft.debloatPreset;
  const apps = postApps(), targets = state.snapshot?.targets ?? [];
  const check = missingAfterFormat(), win10 = Number(state.hardware?.build) > 0 && Number(state.hardware?.build) < 22000;
  const flip = (k: string) => { if (!c.post.delete(k)) c.post.add(k); render(); };
  const count = (group: "postApps" | "restore", list: { id: string }[]) => `${list.filter(x => sets[group].has(x.id)).length} de ${list.length}`;
  const title = `Optimizar Windows (${PRESET_LABEL[preset] ?? preset}, ${plural(postRules(preset).length, "ajuste", "ajustes")})`;
  return {
    title: "Dejá el Windows nuevo listo", lead: "Marcá lo que querés. Se hace todo junto y en orden.", next: "Hacerlo ahora", icon: Sparkles,
    body: <>
      {check && check.kept.length > 0 && (check.gone.length ? <Warnings list={[`No encuentro ${check.gone.map(p => p.label || p.name).join(", ")}. Si está en otro disco, revisá que esté conectado y volvé a revisar la PC (F5).`]} /> : <Note icon={ShieldCheck}>Siguen en su lugar: {check.kept.map(p => p.label || p.name).join(", ")}.</Note>)}
      {win10 && <div className="flex items-center gap-3.5 rounded-xl border border-primary/40 bg-primary/8 p-4"><ShieldCheck className="size-5.5 shrink-0 text-accent" /><div className="flex-1"><p className="text-[14.5px] font-semibold">Seguir recibiendo actualizaciones de Windows 10</p><p className="mt-0.5 text-[13px] text-muted">Hacelo antes de optimizar. Buscá actualizaciones, reiniciá y tocá «Inscribirse ahora». Pide una cuenta de Microsoft con permisos de administrador y dura hasta el 12 de octubre de 2027.</p></div><Button onClick={() => run(openEsu)}>Abrir Windows Update</Button></div>}
      {preset !== "none" && (isAdmin() ? <Choice multi on={c.post.has("debloat")} icon={<BrushCleaning />} title={title} text="Quita telemetría, publicidad y apps de relleno. Se puede deshacer." onClick={() => flip("debloat")} />
        : <div className="flex items-center gap-3.5 rounded-xl border border-warn/30 bg-warn/8 p-4"><BrushCleaning className="size-5.5 shrink-0 text-warn" /><div className="flex-1"><p className="text-[14.5px] font-semibold">{title}</p><p className="mt-0.5 text-[13px] text-muted">Necesita permisos de administrador. Lo que ya marcaste se mantiene.</p></div><Button onClick={() => run(relaunchAdmin)}>Abrir como administrador</Button></div>)}
      {targets.length > 0 && <><Choice multi on={c.post.has("restore")} icon={<RotateCcw />} title={`Restaurar mi respaldo (${count("restore", targets)})`} text="Devuelve tus datos a su lugar. Lo que ya exista no se pisa." onClick={() => flip("restore")} />{c.post.has("restore") && <div className="pl-4"><PickGroups items={targets.map(t => ({ id: t.id, title: t.label, group: t.group || "Otros", mark: <Mark art={backupIcons[t.id]} />, sub: t.path ? <span className="break-all">{t.path}</span> : "Sin destino: elegilo en Avanzado, Restaurar", disabled: !t.path }))} isOn={id => sets.restore.has(id)} onPick={(ids, on) => easyPick("restore", ids, on)} /></div>}</>}
      {apps.length > 0 && <><Choice multi on={c.post.has("apps")} icon={<AppWindow />} title={`Reinstalar programas (${count("postApps", apps)})`} text="Se bajan de su fuente oficial y se instalan solos." onClick={() => flip("apps")} />{c.post.has("apps") && <div className="pl-4"><PickGroups items={apps.map(a => ({ id: a.id, title: a.name, group: a.group, mark: <Mark art={programIcon(a.id)} icon={AppWindow} /> }))} isOn={id => sets.postApps.has(id)} onPick={(ids, on) => easyPick("postApps", ids, on)} /></div>}</>}
      <Choice multi on={c.post.has("runtimes")} icon={<Gamepad2 />} title="Librerías para juegos" text="DirectX, Visual C++ 2005 a 2022, .NET 8, XNA y OpenAL." onClick={() => flip("runtimes")} />
      {!targets.length && <Note icon={RotateCcw}>Todavía no encontramos tu respaldo. <Link onClick={() => run(findBackup)}>Elegir el disco donde está</Link></Note>}
      <Note icon={Info}>También podés <Link onClick={() => jumpAdvanced("folders")}>mover tus carpetas</Link>, <Link onClick={() => jumpAdvanced("windows")}>ver todos los ajustes</Link> o <Link onClick={() => jumpAdvanced("drivers")}>revisar controladores</Link>.</Note>
    </>,
  };
}

/** Un pendrive recién creado no tiene plan, aunque quede la copia local del anterior. */
export const savedPlan = () => state.planDraft.usbSavedPath || (!state.usbCreated && state.wizard?.planPath);

/** Marca por adelantado lo que conviene, una sola vez, cuando llegan los datos. */
function useSeeds(c: EasyChoice) {
  useEffect(() => {
    let changed = false;
    if (state.easyStep === 1 && c.usbStage === "custom" && !c.hardwareSeeded) { c.hardwareSeeded = true; if (state.sheet) seedHardware(); else run(loadSheet); }
    if (state.easyStep === 2 && c.backupStage === "items" && !c.backupSeeded && state.local) { c.backupSeeded = true; if (!sets.backup.size) presetBackup("safe"); }
    if (state.easyStep === 3) {
      const apps = installedApps();
      if (!c.appsSeeded && apps.length) { c.appsSeeded = true; for (const a of apps) sets.apps.add(a.id); changed = true; }
      if (!state.planDest && defaultDest()) { state.planDest = defaultDest(); changed = true; }
    }
    if (state.easyStep === 5 && !c.postSeeded && (postApps().length || state.snapshot?.targets.length)) {
      c.postSeeded = true; changed = true;
      for (const a of postApps()) sets.postApps.add(a.id);
      for (const t of state.snapshot?.targets ?? []) if (t.path) sets.restore.add(t.id);
      if (state.snapshot?.targets.length) c.post.add("restore");
    }
    if (changed) render();
  });
}

export function EasyView() {
  const c = easy(), step = state.easyStep;
  useSeeds(c);
  const r = [stepUsb, stepBackup, stepPlan, stepBoot, stepPost][step - 1](c);
  const Next = r.icon ?? ArrowRight;
  const canBack = step > 1 || c.usbStage !== "os";
  return (
    <div className="mx-auto flex min-h-full max-w-4xl flex-col gap-5">
      {state.wizard?.formattedDetected && step !== 5 && <button type="button" onClick={() => goStep(5)} className="flex items-center gap-3 rounded-xl border border-ok/30 bg-ok/8 px-4 py-3 text-left text-[13.5px]"><Check className="size-5 text-ok" /><span className="flex-1"><strong className="font-semibold">Esta PC se formateó hace poco.</strong> Tu plan de {state.wizard.plan?.sourceBoard || "la PC anterior"} está listo, seguí con el último paso.</span><ArrowRight className="size-4" /></button>}
      <nav aria-label="Pasos" className="grid grid-cols-5 gap-2">{STEPS.map((name, i) => <button key={name} type="button" aria-current={i + 1 === step ? "step" : undefined} onClick={() => goStep(i + 1)} className={cn("group text-left text-[12.5px] text-subtle hover:text-fg", i + 1 === step && "font-medium text-fg")}><span className={cn("mb-1.5 block h-1 rounded-full bg-raised transition-colors", i + 1 < step && "bg-primary/50", i + 1 === step && "bg-primary")} />{name}</button>)}</nav>
      <section key={`${step}${c.usbStage}${c.backupStage}`} className="grid flex-1 animate-enter content-start gap-4"><header className="mb-1"><h1 className="text-[26px] leading-tight font-semibold">{r.title}</h1><p className="mt-1.5 max-w-2xl text-[14.5px] text-muted">{r.lead}</p></header>{r.body}</section>
      <footer className="sticky -bottom-8 z-20 -mx-6 flex items-center gap-3 border-t bg-bg px-6 py-4">{canBack && <Button size="lg" variant="ghost" icon={<ArrowLeft />} onClick={easyBack}>Atrás</Button>}<div className="ml-auto flex gap-2">{r.skip}<Button size="lg" variant="primary" disabled={state.busy || r.disabled} onClick={() => run(easyNext)}>{r.next ?? "Siguiente"}<Next /></Button></div></footer>
    </div>
  );
}
