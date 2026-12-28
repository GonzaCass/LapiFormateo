import {
  AppWindow, BrushCleaning, CircleCheck, Cloud, Copy, Disc3, Download, ExternalLink, FileArchive, FilePlus, FolderOpen, FolderPlus, Gamepad2, HardDrive, History, Laptop, Package, RefreshCw, RotateCcw, Save, ShieldCheck, Terminal, Trash2, Undo2, Usb, type LucideIcon,
} from "lucide-react";
import { useEffect, useRef, type ReactNode } from "react";
import * as act from "./actions";
import { UNATTEND } from "./Easy";
import { backupIcons, driverGlyph, osIcons, programIcon, vendorIcon, windowsApps } from "./icons";
import { cn, num, plural } from "./kit/lib";
import { Button, Card, Empty, Field, Input, Loading, Progress, Tabs, Tag, type Tone } from "./kit/ui";
import { AdminNotice, Chips, Head, Help, Job, Mark, Name, Note, OptionCards, Path, PathBox, PickTable, SearchBox, SelectionBar } from "./parts";
import { call, gb, hasUpdate, isAdmin, patch, render, state, type Page } from "./store";

const { run, navigate } = act;
const loadingLocal = () => !state.local && !state.errors.local;
const Go = ({ to, icon: Icon, primary, children }: { to: Page; icon: LucideIcon; primary?: boolean; children: ReactNode }) => <Button variant={primary ? "primary" : "outline"} icon={<Icon />} onClick={() => navigate(to)}>{children}</Button>;
const byGroup = <T extends { group: string }>(items: T[], total = "Todos") => [{ id: "all", label: total, count: items.length }, ...[...Map.groupBy(items, i => i.group)].map(([g, l]) => ({ id: g, label: g, count: l.length }))];

function Disks() {
  return <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-3">{(state.hardware?.volumes ?? []).map(d => { const pct = d.size ? Math.round((1 - d.free / d.size) * 100) : 0; return (
    <div key={d.root} className="rounded-xl border bg-surface p-4"><div className="mb-2.5 flex items-center gap-2"><HardDrive className="size-4 text-accent" /><span className="min-w-0 flex-1 truncate text-[13.5px] font-medium">{d.root} {d.label || "Disco local"}</span>{d.separate != null && <Tag tone={d.separate ? "ok" : "neutral"}>{d.separate ? "Otro disco" : "Sistema"}</Tag>}</div><Progress value={pct} tone={pct >= 85 ? "warn" : "primary"} /><p className="mt-2 text-[12.5px] text-muted">{gb(d.free)} libres de {gb(d.size)}</p></div>); })}</div>;
}

export function HomeView() {
  const hw = state.hardware, data = state.local?.backup.filter(t => t.present).length;
  const versions = Object.values(state.versions ?? {}), installed = versions.filter(v => v.installed).length, updates = versions.filter(hasUpdate).length;
  const drivers = (state.asus?.length ?? 0) + (state.updates?.length ?? 0);
  const specs: [string, (string | undefined)[]][] = [["Sistema", [hw ? `${hw.os} (${hw.build})` : undefined]], ["Procesador", [hw?.cpu]], ["Gráficos", hw?.gpus ?? []], ["Memoria", [hw?.memory ? gb(hw.memory) : undefined]]];
  const row = (to: Page, Icon: LucideIcon, title: string, text: string, badge?: ReactNode) => <button type="button" onClick={() => navigate(to)} className="flex w-full items-center gap-3.5 border-b py-3 text-left transition-colors last:border-0 hover:bg-raised/50"><Icon className="size-5 shrink-0 text-accent" /><span className="min-w-0 flex-1"><span className="block text-[13.5px] font-medium">{title}</span><span className="block text-[12.5px] text-muted">{text}</span></span>{badge}</button>;
  return (
    <>
      <Card>
        <div className="flex flex-wrap items-start gap-6">
          <Mark art={vendorIcon(`${hw?.manufacturer} ${hw?.board}`)} icon={Laptop} className="size-14 [&_img]:size-10 [&_svg]:size-7" />
          <div className="min-w-72 flex-1"><h1 className="text-xl font-semibold">{hw?.board ?? (state.errors.hardware ? "No se pudo leer el equipo" : "Leyendo el equipo…")}</h1><dl className="mt-3 grid grid-cols-[6.5rem_1fr] gap-y-1.5 text-[13.5px]">{specs.map(([label, values]) => <div key={label} className="contents"><dt className="text-muted">{label}</dt><dd className="selectable">{values.filter(Boolean).map(v => <div key={v}>{v}</div>)}{!values.some(Boolean) && "…"}</dd></div>)}</dl></div>
          <div className="flex flex-col gap-2"><Go to="backup" icon={Save} primary>Crear respaldo</Go><Go to="restore" icon={RotateCcw}>Restaurar</Go><Go to="usb" icon={Usb}>Crear USB</Go></div>
        </div>
      </Card>
      <Disks />
      <div className="grid gap-4 lg:grid-cols-2">
        <Card title="Antes de formatear">{row("backup", Save, "Respaldo", data == null ? "Buscando tus datos…" : `${plural(data, "lugar", "lugares")} con datos para guardar.`)}{row("usb", Usb, "USB de instalación", "Windows, Linux y consolas retro.")}{row("restore", History, "Respaldos anteriores", hw?.recent ? "Encontramos uno reciente." : "Abrí o verificá uno que ya tengas.", hw?.recent && <Tag tone="ok">Disponible</Tag>)}</Card>
        <Card title="Después de formatear">{row("drivers", Package, "Controladores", "De Windows Update y del fabricante de la placa.", drivers > 0 && <Tag tone="accent">{drivers}</Tag>)}{row("apps", AppWindow, "Programas", state.versions ? `${plural(installed, "instalado", "instalados")} del catálogo.` : "Buscando versiones…", updates > 0 && <Tag tone="warn">{plural(updates, "actualización", "actualizaciones")}</Tag>)}{row("windows", BrushCleaning, "Ajustar Windows", "Quitá telemetría, Copilot y apps de relleno.")}</Card>
      </div>
    </>
  );
}

export function BackupView() {
  const all = state.local?.backup ?? [], base = all.filter(i => state.showMissing || i.present), sum = state.local?.folderSummary;
  const q = state.backupFilter.toLowerCase();
  const rows = base.filter(i => (state.backupGroup === "all" || i.group === state.backupGroup) && `${i.label} ${i.group} ${i.path}`.toLowerCase().includes(q));
  const where = (i: (typeof all)[number]): [string, Tone] => !i.present ? ["Sin datos", "neutral"] : i.running.length ? [`Cerrá ${i.running.join(", ")}`, "warn"] : !i.onSystemDrive && i.drive ? [`A salvo en ${i.drive}`, "accent"] : i.group === "Archivos personales" ? [`En ${i.drive || "C:\\"}, se borra`, "warn"] : ["Encontrado", "ok"];
  return (
    <>
      <Head title="Crear respaldo" detail="Marcá lo que querés conservar y elegí un disco que no vayas a formatear."><Button icon={<FolderPlus />} onClick={() => run(() => act.addBackup(true))}>Agregar carpeta</Button><Button icon={<FilePlus />} onClick={() => run(() => act.addBackup(false))}>Agregar archivo</Button></Head>
      <PathBox title="Guardar en" icon={HardDrive} path={state.backupPath} hint="Elegí una carpeta en otro disco" action={<div className="flex gap-2">{sum?.suggestedBackupOnFoldersDrive && sum.suggestedBackupOnFoldersDrive !== state.backupPath && <Button size="sm" variant="ghost" onClick={() => patch({ backupPath: sum.suggestedBackupOnFoldersDrive! })}>Usar {sum.primarySeparateDrive}</Button>}<Button size="sm" onClick={() => run(() => act.choosePath("backupPath"))}>{state.backupPath ? "Cambiar" : "Elegir"}</Button></div>} />
      {sum && <Card title="Tus carpetas personales" action={<Help id="backup:diagnosis" label="Tus carpetas personales" />}><p className="mb-3 text-[13px] text-muted">{sum.layout === "all_separate" ? `Todas están fuera de ${sum.systemDrive}, no se tocan al formatear.` : `${plural(sum.systemCount, "carpeta está", "carpetas están")} en ${sum.systemDrive} y se ${sum.systemCount === 1 ? "borra" : "borran"} al formatear.`}{sum.cloudCount > 0 && ` OneDrive maneja ${sum.cloudCount}.`}</p><div className="flex flex-wrap gap-1.5">{state.local!.folders.map(f => <Tag key={f.key} tone={f.cloud ? "accent" : f.onSystemDrive ? "warn" : "ok"}>{f.label}: {f.cloud ? "OneDrive" : f.drive || sum.systemDrive}</Tag>)}</div></Card>}
      <div className="flex flex-wrap items-center gap-2 text-[13px] text-muted">Marcar rápido:<Chips items={[["safe", `Todo lo de ${sum?.systemDrive ?? "C:\\"}`], ["essential", "Navegadores e IA"], ["gaming", "Juegos y periféricos"], ["dev", "Desarrollo"], ["userC", "Carpetas personales"]].map(([id, label]) => ({ id, label }))} onChange={act.presetBackup} /></div>
      <div className="flex flex-wrap items-center gap-4"><SearchBox label="Buscar" value={state.backupFilter} onChange={v => patch({ backupFilter: v })} /><label className="flex items-center gap-2 text-[13px]"><input type="checkbox" className="size-4" checked={state.showMissing} onChange={e => patch({ showMissing: e.target.checked })} />Mostrar también lo que no tenés</label></div>
      <Chips items={byGroup(base)} value={state.backupGroup} onChange={g => patch({ backupGroup: g })} />
      <PickTable group="backup" head={["Qué", "Dónde está", "Estado"]} loading={loadingLocal()} empty={state.errors.local || "No hay nada con ese filtro."} rows={rows.map(i => { const [text, tone] = where(i); return { id: i.id, label: i.label, disabled: !i.present, cells: [<Name label={i.label} sub={i.group} mark={<Mark art={backupIcons[i.id]} />} />, <Path>{i.path}</Path>, <Tag tone={tone}>{text}</Tag>] }; })} />
      <SelectionBar group="backup"><Job primary group="backup" icon={Save} ready={!!state.backupPath} onClick={act.backup}>Crear respaldo</Job></SelectionBar>
    </>
  );
}

export function RestoreView() {
  const s = state.snapshot;
  return (
    <>
      <Head title="Restaurar respaldo" detail="Devuelve los archivos a su lugar. Podés verificar que estén íntegros antes.">{state.hardware?.recent && !s && <Button icon={<History />} onClick={() => run(() => act.openSnapshot(true))}>Abrir el encontrado</Button>}<Button variant={s ? "outline" : "primary"} icon={<FolderOpen />} onClick={() => run(() => act.openSnapshot())}>Abrir respaldo</Button></Head>
      {s && <PathBox title={`${num(s.files)} archivos${s.created ? `, ${new Date(s.created).toLocaleString("es-AR", { dateStyle: "medium", timeStyle: "short" })}` : ""}`} path={s.root} icon={FileArchive} action={s.issues ? <Tag tone="warn">{plural(s.issues, "archivo no se pudo copiar", "archivos no se pudieron copiar")}</Tag> : undefined} />}
      <PickTable group="restore" head={["Qué", "Archivos", "Vuelve a", ""]} empty={s ? "El respaldo no tiene nada para recuperar." : "Abrí un respaldo para ver qué tiene."} rows={(s?.targets ?? []).map(t => ({ id: t.id, label: t.label, cells: [<Name label={t.label} sub={t.group} mark={<Mark art={backupIcons[t.id]} />} />, num(t.count), t.path ? <Path>{t.path}</Path> : <Tag tone="warn">Elegí el destino</Tag>, <Button size="sm" variant="ghost" onClick={() => run(() => act.restorePath(t.id))}>Cambiar</Button>] }))} />
      {s && <><label className="flex items-center gap-2 text-[13px]"><input type="checkbox" className="size-4" checked={state.replace} onChange={e => patch({ replace: e.target.checked })} />Reemplazar los archivos distintos y guardar una copia .bak<Help id="restore:replace" label="Reemplazar los archivos distintos" /></label><SelectionBar group="restore"><Button icon={<ShieldCheck />} disabled={state.busy} onClick={() => run(act.verify)}>Verificar</Button><Job primary group="restore" icon={RotateCcw} onClick={act.restore}>Restaurar</Job></SelectionBar></>}
    </>
  );
}

export function FoldersView() {
  return (
    <>
      <Head title="Carpetas de usuario" detail="Pasá Documentos, Descargas y las demás a otro disco. Los originales se conservan." />
      <PathBox title="Moverlas a" icon={HardDrive} path={state.folderPath} hint="Elegí una carpeta en otro disco" action={<Button size="sm" onClick={() => run(() => act.choosePath("folderPath"))}>{state.folderPath ? "Cambiar" : "Elegir"}</Button>} />
      <Disks />
      <PickTable group="folders" head={["Carpeta", "Ahora", "Va a quedar en"]} loading={loadingLocal()} empty={state.errors.local || "No se encontraron carpetas."} rows={(state.local?.folders ?? []).map(f => ({ id: f.key, label: f.label, disabled: f.cloud, cells: [<Name label={f.label} mark={<Mark art={f.cloud ? "onedrive" : null} icon={f.cloud ? Cloud : FolderOpen} />} />, <Path>{f.current}</Path>, f.cloud ? <Tag tone="accent">La maneja OneDrive</Tag> : state.folderPath ? <Path>{state.folderPath.replace(/\\$/, "")}\{f.subfolder}</Path> : <span className="text-subtle">Sin elegir</span>] }))} />
      <SelectionBar group="folders"><Job group="folders" icon={Undo2} onClick={() => act.moveFolders(true)}>Volver a como estaban</Job><Job primary group="folders" icon={FolderOpen} ready={!!state.folderPath} onClick={() => act.moveFolders(false)}>Mover</Job></SelectionBar>
    </>
  );
}

export function DriversView() {
  const admin = isAdmin(), count = (n?: number) => (n ? ` (${n})` : "");
  return (
    <>
      <Head title="Controladores" detail="Los que ofrece Windows Update, los del fabricante o una copia de los que ya tenés."><Tabs value={state.tab} onChange={tab => patch({ tab })} options={[{ value: "asus", label: `ASUS${count(state.asus?.length)}` }, { value: "updates", label: `Windows Update${count(state.updates?.length)}` }, { value: "offline", label: "Sin conexión" }]} /></Head>
      {state.tab === "asus" && <>
        <PathBox title={state.hardware?.board ?? "Detectando la placa…"} path="El catálogo cubre la ASUS TUF GAMING X870-PLUS WIFI con Windows 11." icon={Package} action={<Button size="sm" icon={<ExternalLink />} onClick={() => run(() => act.open("asus"))}>Soporte ASUS</Button>} />
        <PickTable group="asus" head={["Controlador", "Fecha", "Coincidencia"]} loading={!state.asus && !state.errors.asus} empty={state.errors.asus || "No hay controladores para tu placa."} rows={(state.asus ?? []).map(d => ({ id: d.id, label: d.name, cells: [<Name label={d.name} sub={`${d.category}, ${d.version}`} mark={<Mark art={vendorIcon(d.name) || "asus"} icon={driverGlyph(`${d.category} ${d.name}`)} />} />, <span className="whitespace-nowrap">{d.date}</span>, <Tag tone={/detectado/.test(d.match) ? "ok" : "neutral"}>{d.match}</Tag>] }))} />
        <SelectionBar group="asus"><Job primary group="asus" icon={Download} onClick={act.downloadAsus}>Descargar</Job></SelectionBar>
      </>}
      {state.tab === "updates" && <>
        <AdminNotice>Para instalar controladores hace falta abrir LapiFormateo como administrador.</AdminNotice>
        <PickTable group="updates" head={["Controlador", "Fabricante", "Estado"]} loading={!state.updates && !state.errors.updates} empty={state.errors.updates || "Windows Update no ofrece controladores pendientes."} rows={(state.updates ?? []).map(d => ({ id: d.id, label: d.name, cells: [<Name label={d.name} sub={[d.class, d.hardwareId].filter(Boolean).join(", ")} mark={<Mark art={vendorIcon(d.provider) || vendorIcon(d.name)} icon={driverGlyph(`${d.class} ${d.name}`)} />} />, d.provider, <Tag tone="ok">{d.downloaded ? "Descargado" : "Compatible"}</Tag>] }))} />
        <SelectionBar group="updates"><Button variant="ghost" icon={<ExternalLink />} onClick={() => run(() => act.open("windowsUpdate"))}>Windows Update</Button><Job group="updates" icon={Download} ready={admin} onClick={() => act.applyUpdates(false)}>Descargar</Job><Job primary group="updates" icon={CircleCheck} ready={admin} onClick={() => act.applyUpdates(true)}>Instalar</Job></SelectionBar>
      </>}
      {state.tab === "offline" && <>
        <AdminNotice>Para exportar o instalar controladores hace falta abrir LapiFormateo como administrador.</AdminNotice>
        <div className="grid gap-4 lg:grid-cols-2"><Card title="Guardar los que tenés" action={<Help id="drivers:offline-export" label="Guardar los que tenés" />}><p className="mb-4 text-[13px] text-muted">Es opcional. Sirve si después de formatear te quedás sin internet.</p><Button variant="primary" icon={<Download />} disabled={!admin || state.busy} onClick={() => run(act.exportDrivers)}>Exportar</Button></Card><Card title="Instalar desde una carpeta"><p className="mb-4 text-[13px] text-muted">Elegí la carpeta que exportaste. Windows aplica los que coincidan con tu equipo.</p><Button icon={<FolderOpen />} disabled={!admin || state.busy} onClick={() => run(act.importDrivers)}>Elegir carpeta</Button></Card></div>
      </>}
    </>
  );
}

export function AppsView() {
  const catalog = state.local?.apps ?? [], runtimes = state.local?.runtimes ?? [];
  return (
    <>
      <Head title="Programas" detail="Instalá, actualizá o quitá programas y librerías."><Tabs value={state.appsTab} onChange={tab => { patch({ appsTab: tab }); if (tab === "uninstaller" && !state.installedApps) act.discover("installedApps"); }} options={[{ value: "catalog", label: "Catálogo" }, { value: "runtimes", label: "Librerías" }, { value: "uninstaller", label: "Desinstalar" }]} /></Head>
      {state.appsTab === "catalog" && <Catalog catalog={catalog} />}
      {state.appsTab === "runtimes" && <>
        <div className="flex flex-wrap items-center gap-2 text-[13px] text-muted">Marcar rápido:<Chips items={[{ id: "gaming", label: "Pack para juegos" }, { id: "vc", label: "Todos los Visual C++" }, { id: "dotnet", label: "Todos los .NET" }]} onChange={act.presetRuntimes} /><span className="ml-auto flex items-center gap-1"><Button disabled={!isAdmin() || state.busy} title={isAdmin() ? undefined : "Hace falta abrir como administrador"} onClick={() => run(act.enableNetFx3)}>Activar .NET 3.5</Button><Help id="apps:netfx3" label=".NET Framework 3.5" /></span></div>
        {loadingLocal() && <Loading />}
        {[...Map.groupBy(runtimes, r => r.group)].map(([g, list]) => <section key={g}><h2 className="mb-2.5 text-[14.5px] font-semibold">{g}</h2><OptionCards group="runtimes" items={list.map(r => ({ id: r.id, label: r.name, description: r.description, help: `runtime:${r.id}`, tags: r.gamingPack && <Tag tone="accent">Pack para juegos</Tag> }))} /></section>)}
        <SelectionBar group="runtimes"><Job primary group="runtimes" icon={Download} onClick={act.installRuntimes}>Instalar</Job></SelectionBar>
      </>}
      {state.appsTab === "uninstaller" && <Uninstaller />}
    </>
  );
}
function Catalog({ catalog }: { catalog: NonNullable<typeof state.local>["apps"] }) {
  const v = state.versions, installed = catalog.filter(a => v?.[a.id]?.installed), updates = catalog.filter(a => hasUpdate(v?.[a.id])), q = state.appFilter.toLowerCase(), g = state.appGroup;
  const rows = catalog.filter(a => (g === "all" || (g === "installed" ? installed.includes(a) : g === "updates" ? updates.includes(a) : a.group === g)) && `${a.name} ${a.group} ${a.id} ${a.description ?? ""}`.toLowerCase().includes(q));
  const channel = (a: (typeof catalog)[number]) => (a.source === "Official" ? "Sitio oficial" : a.source === "Store" ? "Microsoft Store" : a.source === "Web" ? "App web" : a.source) + (a.portable ? ", portable" : "");
  const [first, ...groups] = byGroup(catalog);
  return (
    <>
      <div className="flex flex-wrap items-center gap-2"><SearchBox label="Buscar programas" value={state.appFilter} onChange={x => patch({ appFilter: x })} /><div className="ml-auto flex gap-2">{state.local && !state.local.winget && <Button onClick={() => run(() => act.open("appInstaller"))}>Instalar WinGet</Button>}<Button variant="ghost" icon={<FolderOpen />} onClick={() => run(() => (state.downloads ? call("openPath", { path: state.downloads }) : act.open("installers")))}>Instaladores</Button><Button variant="ghost" icon={<FolderOpen />} onClick={() => run(() => act.open("portable"))}>Portables</Button></div></div>
      <Chips items={[first, ...(v ? [{ id: "installed", label: "Instalados", count: installed.length }] : []), ...(updates.length ? [{ id: "updates", label: "Para actualizar", count: updates.length }] : []), ...groups]} value={g} onChange={x => patch({ appGroup: x })} />
      <PickTable group="apps" head={["Programa", "Tenés", "Última", ""]} loading={loadingLocal()} empty={state.errors.local || "No hay programas con ese filtro."} rows={rows.map(a => { const ver = v?.[a.id], up = hasUpdate(ver); return { id: a.id, label: a.name, cells: [<Name label={a.name} sub={<>{(a.description || a.group).replace(/\.$/, "")}. <span className="text-muted">{channel(a)}</span></>} mark={<Mark art={programIcon(a.id)} icon={AppWindow} />} />, ver?.installed ? <Tag tone={up ? "warn" : "ok"}>{ver.installed}</Tag> : <span className="text-subtle">{v || state.errors.versions ? "No" : "…"}</span>, <span className={cn("text-muted", up && "text-fg")}>{ver?.latest || (a.source === "Web" ? "En línea" : "Estable")}</span>, <Button size="icon" variant="ghost" aria-label={`Sitio de ${a.name}`} title="Abrir su sitio" onClick={() => run(() => act.open("vendor", a.id))}><ExternalLink /></Button>] }; })} />
      <SelectionBar group="apps"><Job group="apps" icon={Download} onClick={() => act.packages(false)}>Solo descargar</Job><Job primary group="apps" icon={CircleCheck} onClick={() => act.packages(true)}>Instalar o actualizar</Job></SelectionBar>
    </>
  );
}
function Uninstaller() {
  const q = state.installedFilter.toLowerCase(), list = (state.installedApps ?? []).filter(a => `${a.name} ${a.publisher} ${a.version}`.toLowerCase().includes(q));
  return (
    <>
      <div className="flex flex-wrap items-center gap-2"><SearchBox label="Buscar en tus programas" value={state.installedFilter} onChange={v => patch({ installedFilter: v })} /><div className="ml-auto flex items-center gap-2"><Button icon={<RefreshCw />} disabled={state.busy} onClick={() => run(() => act.discover("installedApps"))}>Actualizar</Button><Button icon={<BrushCleaning />} disabled={state.busy} onClick={() => run(act.cleanTemp)}>Limpiar temporales</Button><Help id="apps:cleanTemp" label="Limpiar temporales" /></div></div>
      <Card>{!state.installedApps && !state.errors.installedApps ? <Loading>Leyendo tus programas…</Loading> : !list.length ? <Empty>{state.errors.installedApps || "No hay programas con ese nombre."}</Empty> : <ul className="divide-y">{list.map(a => <li key={a.id} className="flex items-center gap-3 py-2.5"><div className="min-w-0 flex-1"><div className="truncate text-[13.5px] font-medium">{a.name}</div><div className="truncate text-[12.5px] text-subtle">{[a.publisher, a.version, a.installDate].filter(Boolean).join(", ")}</div></div><Button size="sm" variant="dangerOutline" icon={<Trash2 />} disabled={state.busy} onClick={() => run(() => act.uninstallApp(a))}>Desinstalar</Button></li>)}</ul>}</Card>
    </>
  );
}

const OsCard = ({ id, name, text, tag, tone, icon, onGet }: { id: string; name: string; text: string; tag: string; tone: Tone; icon: LucideIcon; onGet: () => void }) => (
  <article className="flex flex-col gap-3 rounded-xl border p-3.5"><div className="flex gap-3"><Mark art={osIcons[id] ? `svg:${id}` : null} icon={icon} /><div className="min-w-0"><h3 className="text-[13.5px] font-medium">{name}</h3><p className="mt-0.5 text-[12.5px] leading-snug text-muted">{text}</p></div></div><div className="mt-auto flex items-center justify-between"><Tag tone={tone}>{tag}</Tag><Button size="sm" icon={<Download />} onClick={onGet}>Bajar</Button></div></article>
);
export function UsbView() {
  const admin = isAdmin(), win = state.usbTab === "windows", iso = state.iso, img = state.linuxImage, drives = state.usbDrives, ready = admin && !state.busy && drives?.some(d => d.number === state.usbDisk);
  return (
    <>
      <Head title="USB de instalación" detail="Bajá la imagen, elegí el pendrive y grabalo."><Tabs value={state.usbTab} onChange={usbTab => patch({ usbTab })} options={[{ value: "windows", label: "Windows" }, { value: "linux", label: "Linux y retro" }]} /></Head>
      <AdminNotice>Para grabar un pendrive hace falta abrir LapiFormateo como administrador.</AdminNotice>
      <Card title="Imagen">
        <PathBox icon={Disc3} title={(win ? iso?.name : img?.name) ?? (win ? "Elegí el archivo .iso de Windows" : "Elegí la imagen (.iso, .img o .img.gz)")} path={win ? iso?.path : img?.path} hint="Sin elegir" action={<Button size="sm" variant={(win ? iso : img) ? "outline" : "primary"} disabled={state.busy} onClick={() => run(win ? act.chooseIso : act.chooseLinuxImage)}>{(win ? iso : img) ? "Cambiar" : "Elegir"}</Button>} />
        {win && iso && <div className="mt-3 flex flex-wrap gap-1.5"><Tag>{gb(iso.size)}</Tag><Tag tone="ok">UEFI</Tag>{iso.needsSplit && <Tag>Se divide sola para entrar en FAT32</Tag>}{iso.editions?.map(e => <Tag key={e}>{e}</Tag>)}</div>}
        {!win && img && <div className="mt-3 flex flex-wrap gap-1.5"><Tag>{img.format}</Tag><Tag>{img.size < 1073741824 ? `${Math.round(img.size / 1048576)} MB` : gb(img.size)}</Tag>{img.compressed && <Tag tone="ok">Se descomprime sola</Tag>}</div>}
        <details className="mt-4"><summary className="text-[13.5px] font-medium text-accent">¿No la tenés? Bajala de acá</summary><div className="mt-3 grid gap-2.5 sm:grid-cols-2 xl:grid-cols-3">{win ? state.local?.windowsVersions.map(w => <OsCard key={w.id} id={w.id} name={w.name} text={w.description} tag={w.tag} tone={w.supportsUnattend ? "ok" : "neutral"} icon={Disc3} onGet={() => run(() => act.openWinIso(w.id))} />) : state.local?.linuxDistros.map(d => <OsCard key={d.id} id={d.id} name={d.name} text={d.description} tag={d.category} tone="neutral" icon={d.category === "Retro Gaming" ? Gamepad2 : Disc3} onGet={() => run(() => act.open("distro", d.id))} />)}</div></details>
      </Card>
      {win && <Card title="Cómo se instala (Windows 10 y 11)" action={<Button size="sm" variant="ghost" disabled={state.busy} onClick={() => run(act.exportUnattend)}>Exportar estos ajustes</Button>}><div className="grid gap-x-6 md:grid-cols-2">{UNATTEND.map(([k, , t, d]) => <label key={k} className="flex cursor-pointer items-start gap-3 py-2"><input type="checkbox" className="mt-0.5 size-4 shrink-0" checked={state.unattend[k]} onChange={e => act.setUnattend(k, e.target.checked)} /><span className="min-w-0 flex-1"><span className="block text-[13.5px] font-medium">{t}</span><span className="block text-[12.5px] text-muted">{d}</span></span><Help id={`unattend:${k}`} label={t} desc={d} /></label>)}</div><div className="mt-3 max-w-sm"><Field label="Nombre del usuario local (opcional)"><Input maxLength={20} value={state.unattend.localUser} onChange={e => { state.unattend.localUser = e.target.value; render(); }} /></Field></div></Card>}
      <Card title="Pendrive" action={<Button size="sm" icon={<RefreshCw />} disabled={state.busy} onClick={() => run(act.refreshUsb)}>Buscar</Button>}>
        {!drives ? <Loading>Buscando pendrives…</Loading> : !drives.length ? <Empty>No hay ninguno conectado.</Empty> : <div role="radiogroup" className="grid gap-2">{drives.map(d => <label key={d.number} className="flex cursor-pointer items-center gap-3 rounded-lg border p-3 has-checked:border-primary/60 has-checked:bg-primary/8"><input type="radio" name="usb" className="size-4" checked={state.usbDisk === d.number} onChange={() => patch({ usbDisk: d.number })} /><Usb className="size-5 text-muted" /><span className="flex-1"><span className="block text-[13.5px] font-medium">{d.friendlyName || `Pendrive ${d.number}`}</span><span className="text-[12.5px] text-muted">Disco {d.number}, {d.letters?.length ? d.letters.join(", ") : "sin letra"}</span></span><Tag tone={d.size < 4 * 1073741824 ? "warn" : "neutral"}>{gb(d.size)}</Tag></label>)}</div>}
        <div className="mt-4 flex items-center justify-end gap-3"><span className="text-[13px] text-muted">Se borra todo lo que tenga.</span><Button variant="primary" icon={<Usb />} disabled={!ready || !(win ? iso : img)} onClick={() => run(win ? act.createUsb : act.flashLinuxUsb)}>{win ? "Crear USB" : "Grabar imagen"}</Button></div>
      </Card>
    </>
  );
}

export function WindowsView() {
  const admin = isAdmin(), rules = state.local?.debloat ?? [], active = (on: boolean) => <Tag tone={on ? "ok" : "neutral"}>{on ? "Aplicado" : "Sin aplicar"}</Tag>;
  const groups = [...Map.groupBy(rules, r => r.group)].filter(([g]) => state.debloatGroup === "all" || g === state.debloatGroup);
  return (
    <>
      <Head title="Ajustar Windows" detail="Todo se puede deshacer desde acá."><Tabs value={state.windowsTab} onChange={windowsTab => patch({ windowsTab })} options={[{ value: "debloat", label: "Limpieza y privacidad" }, { value: "inbox", label: "Apps de Windows" }, { value: "tweaks", label: "Explorador" }]} /></Head>
      {state.windowsTab === "debloat" && <>
        <AdminNotice>Algunos ajustes necesitan abrir LapiFormateo como administrador.</AdminNotice>
        <div className="flex flex-wrap items-center gap-2 text-[13px] text-muted">Perfiles:{[["recommended", "Recomendado"], ["gaming", "Juegos"], ["privacy", "Privacidad"]].map(([id, label]) => <span key={id} className="flex items-center"><Button size="sm" onClick={() => act.presetDebloat(id)}>{label}</Button><Help id={`preset:${id}`} label={`Perfil ${label}`} /></span>)}<Button size="sm" className="ml-auto" icon={<History />} disabled={!admin || state.busy} onClick={() => run(act.restorePoint)}>Crear punto de restauración</Button></div>
        <Chips items={byGroup(rules)} value={state.debloatGroup} onChange={g => patch({ debloatGroup: g })} />
        {loadingLocal() && <Loading />}
        {groups.map(([g, list]) => <section key={g}><h2 className="mb-2.5 flex items-baseline gap-2 text-[14.5px] font-semibold">{g}<span className="text-[12.5px] font-normal text-subtle">{list.filter(i => i.active).length} de {list.length} aplicados</span></h2><OptionCards group="debloat" items={list.map(i => ({ id: i.id, label: i.label, description: i.description, help: `debloat:${i.id}`, disabled: i.requiresAdmin && !admin, tags: <>{active(i.active)}{i.requiresAdmin && !admin && <Tag tone="warn">Administrador</Tag>}</> }))} /></section>)}
        <SelectionBar group="debloat"><Job group="debloat" icon={Undo2} onClick={() => act.debloat(true)}>Deshacer</Job><Job primary group="debloat" icon={CircleCheck} onClick={() => act.debloat(false)}>Aplicar</Job></SelectionBar>
      </>}
      {state.windowsTab === "inbox" && <>
        <Note icon={AppWindow}>Se quitan solo de tu cuenta. Las podés volver a bajar de Microsoft Store.</Note>
        <PickTable group="inbox" head={["Aplicación", "Estado", ""]} loading={loadingLocal()} empty={state.errors.inbox || "No hay aplicaciones para quitar."} rows={(state.local?.inbox ?? []).map(i => { const has = state.inbox?.some(id => id.toLowerCase() === i.id.toLowerCase()); return { id: i.id, label: i.label, disabled: has === false, cells: [<Name label={i.label} mark={<Mark art={windowsApps[i.id]} icon={AppWindow} />} />, <Tag tone={has ? "ok" : "neutral"}>{has ? "Instalada" : state.inbox ? "No está" : "…"}</Tag>, <Button size="sm" variant="ghost" icon={<ExternalLink />} onClick={() => run(() => act.open("store", i.id))}>Store</Button>] }; })} />
        <SelectionBar group="inbox"><Button variant="ghost" onClick={() => run(() => act.open("startup"))}>Apps de inicio</Button><Job group="inbox" icon={Trash2} onClick={act.removeApps}>Desinstalar</Job></SelectionBar>
      </>}
      {state.windowsTab === "tweaks" && <>
        {loadingLocal() ? <Loading /> : <OptionCards group="tweaks" items={(state.local?.tweaks ?? []).map(i => ({ id: i.id, label: i.label, description: i.description, help: `tweak:${i.id}`, tags: active(i.active) }))} />}
        <SelectionBar group="tweaks"><Button variant="ghost" onClick={() => run(() => act.open("storage"))}>Almacenamiento</Button><Button variant="ghost" onClick={() => run(() => act.open("capture"))}>Capturas</Button><Job group="tweaks" icon={Undo2} onClick={() => act.tweaks(true)}>Deshacer</Job><Job primary group="tweaks" icon={CircleCheck} onClick={() => act.tweaks(false)}>Aplicar</Job></SelectionBar>
      </>}
    </>
  );
}

const tone = (line: string, t = line.replace(/\b0 (errores|incidencias|conflictos|omitidos)/g, "")) => (/error|fall|incidencia|no coincide|inválid|dañad|rechaz|detuvieron/i.test(t) ? "text-bad" : /omitid|conflicto|requiere|sin cambio|pendiente|advertencia/i.test(t) ? "text-warn" : /verificad|guardado|completad|instalado|exportados|correctos|aplicado|restaurado|lista en/i.test(t) ? "text-ok" : "");
export function ActivityView() {
  const box = useRef<HTMLDivElement>(null), n = state.logs.length;
  useEffect(() => { box.current?.scrollTo(0, box.current.scrollHeight); }, [n]);
  return (
    <>
      <Head title="Actividad" detail="Lo que hizo LapiFormateo desde que lo abriste."><Button icon={<FolderOpen />} onClick={() => run(() => act.open("logs"))}>Abrir registros</Button><Button icon={<Copy />} disabled={!n} onClick={() => run(act.copyLogs)}>Copiar</Button><Button variant="ghost" disabled={!n} onClick={() => patch({ logs: [] })}>Limpiar</Button></Head>
      <div ref={box} role="log" tabIndex={0} aria-label="Registro" className="selectable h-[62vh] overflow-y-auto rounded-xl border bg-rail p-4 font-mono text-[12.5px] leading-relaxed">{!n ? <p className="flex items-center gap-2 text-subtle"><Terminal className="size-4" />Todavía no hiciste ninguna tarea.</p> : state.logs.map((l, i) => { const [, at, text] = /^(\[[\d:]{8}\])?\s*(.*)$/s.exec(l)!; return <p key={i} className={tone(text)}>{at && <span className="mr-2 text-subtle">{at.slice(1, -1)}</span>}{text}</p>; })}</div>
    </>
  );
}
