import { Activity, AppWindow, ArrowLeft, BrushCleaning, FolderInput, HardDriveDownload, House, LoaderCircle, Moon, MonitorPlay, Package, RefreshCw, RotateCcw, Save, ShieldCheck, Sparkles, Sun, Usb, type LucideIcon } from "lucide-react";
import { useEffect, useRef, type ComponentType } from "react";
import { goStep, navigate, returnEasy, run, scan, selfUpdate, setMode, setTheme } from "./actions";
import { ActivityView, AppsView, BackupView, DriversView, FoldersView, HomeView, RestoreView, UsbView, WindowsView } from "./Advanced";
import { EasyView } from "./Easy";
import { resolveHelp } from "./help";
import { Feedback } from "./kit/feedback";
import { cn } from "./kit/lib";
import { Button, Modal, Tabs, Tag } from "./kit/ui";
import { ResizeEdges, useWindowChrome, WindowControls } from "./kit/window";
import { Logo } from "./Logo";
import { call, hasUpdate, patch, useApp, type Page } from "./store";

const PAGES: Record<Page, [string, LucideIcon, ComponentType]> = {
  easy: ["Asistente", Sparkles, EasyView], home: ["Mi PC", House, HomeView], backup: ["Crear respaldo", Save, BackupView], usb: ["USB de instalación", Usb, UsbView], restore: ["Restaurar", RotateCcw, RestoreView],
  folders: ["Carpetas de usuario", FolderInput, FoldersView], drivers: ["Controladores", Package, DriversView], apps: ["Programas", AppWindow, AppsView], windows: ["Ajustar Windows", BrushCleaning, WindowsView], activity: ["Actividad", Activity, ActivityView],
};
const SECTIONS: [string, Page[]][] = [["", ["home"]], ["Antes de formatear", ["backup", "usb"]], ["Después de formatear", ["restore", "folders", "drivers", "apps", "windows"]], ["", ["activity"]]];
const STEPS: [string, LucideIcon][] = [["Sistema y USB", Usb], ["Respaldo", Save], ["Plan al USB", HardDriveDownload], ["Arrancar del USB", MonitorPlay], ["Dejarlo listo", Sparkles]];

export function App() {
  const s = useApp();
  const maximized = useWindowChrome();
  const scroller = useRef<HTMLDivElement>(null);
  const place = `${s.page}${s.easyStep}${s.easyChoice?.usbStage}${s.easyChoice?.backupStage}${s.tab}${s.appsTab}${s.windowsTab}${s.usbTab}`;
  useEffect(() => { scroller.current?.scrollTo(0, 0); }, [place]);
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if (e.key === "F5") { e.preventDefault(); run(scan); }
      if (e.ctrlKey && e.key.toLowerCase() === "f") { const box = document.querySelector<HTMLInputElement>("[data-search]"); if (box) { e.preventDefault(); box.focus(); box.select(); } }
    };
    document.addEventListener("keydown", key);
    return () => document.removeEventListener("keydown", key);
  }, []);
  const item = (key: string, label: string, Icon: LucideIcon, on: boolean, go: () => void, badge?: number) => <button key={key} type="button" aria-current={on ? "page" : undefined} onClick={go} className={cn("flex h-9 items-center gap-2.5 rounded-lg px-2.5 text-left text-[13.5px] text-muted transition-colors hover:bg-hover hover:text-fg", on && "bg-primary/14 font-medium text-fg hover:bg-primary/18 [&_svg]:text-accent")}><Icon className="size-4 shrink-0" /><span className="flex-1 truncate">{label}</span>{!!badge && <span className="text-[12px] text-subtle tabular-nums">{badge}</span>}</button>;
  const badges: Partial<Record<Page, number>> = { backup: s.local?.backup.filter(b => b.present).length, drivers: (s.asus?.length ?? 0) + (s.updates?.length ?? 0), apps: Object.values(s.versions ?? {}).filter(hasUpdate).length, activity: s.logs.length };
  const page = (id: Page) => item(id, PAGES[id][0], PAGES[id][1], s.page === id, () => navigate(id), badges[id]);
  const View = PAGES[s.page][2];
  const help = s.help && resolveHelp(s.help.key, s.help.title, s.help.desc);
  return (
    <>
      <ResizeEdges maximized={maximized} />
      <div className="grid h-full grid-cols-[232px_minmax(0,1fr)]">
        <aside className="flex min-h-0 flex-col gap-4 overflow-y-auto border-r bg-rail p-3">
          <div data-drag className="flex items-center gap-3 px-1.5 pt-1.5"><Logo className="size-8.5 shrink-0" /><div><div className="font-display text-[15px] font-semibold">LapiFormateo</div><div className="text-[11.5px] text-subtle">v{__APP_VERSION__}</div></div></div>
          <Tabs value={s.mode} onChange={setMode} options={[{ value: "easy", label: "Fácil" }, { value: "advanced", label: "Avanzado" }]} />
          <nav className="grid gap-0.5">{s.mode === "easy" ? <>{STEPS.map(([label, Icon], i) => item(label, label, Icon, s.page === "easy" && s.easyStep === i + 1, () => goStep(i + 1)))}<div className="my-2 border-t" />{page("activity")}</> : SECTIONS.map(([title, ids], i) => <div key={i} className="grid gap-0.5">{title && <h2 className="px-2.5 pt-3 pb-1 text-[12px] font-medium text-subtle">{title}</h2>}{ids.map(page)}</div>)}</nav>
          <div className="mt-auto px-2 pb-1 text-[12.5px]"><div className="flex items-center gap-2 text-muted">{s.scan && <LoaderCircle className="size-3.5 animate-spin" />}<span className="truncate">{s.scan ? "Revisando tu PC…" : s.hardware?.os ?? "Sin datos del equipo"}</span></div></div>
        </aside>
        <main className="flex min-h-0 min-w-0 flex-col">
          <header data-drag className="flex h-13 shrink-0 items-center gap-2 border-b pr-2 pl-5">
            {s.mode === "advanced" && s.returnEasyStep != null ? <Button size="sm" icon={<ArrowLeft />} onClick={returnEasy}>Volver al paso {s.returnEasyStep}</Button> : <span className="text-[13.5px] font-medium">{PAGES[s.page][0]}</span>}
            <div className="ml-auto flex items-center gap-1.5">{s.local?.admin && <Tag tone="ok"><ShieldCheck />Administrador</Tag>}{s.selfUpdate?.available && <Button size="sm" variant="primary" onClick={() => run(selfUpdate)}>Actualizar a {s.selfUpdate.latest}</Button>}<Button size="icon" variant="ghost" aria-label="Volver a revisar la PC" title="Volver a revisar la PC (F5)" disabled={s.scan} onClick={() => run(scan)}><RefreshCw className={cn(s.scan && "animate-spin")} /></Button><Button size="icon" variant="ghost" aria-label={s.theme === "dark" ? "Usar tema claro" : "Usar tema oscuro"} title={s.theme === "dark" ? "Tema claro" : "Tema oscuro"} onClick={() => setTheme(s.theme === "dark" ? "light" : "dark")}>{s.theme === "dark" ? <Sun /> : <Moon />}</Button><WindowControls maximized={maximized} /></div>
          </header>
          <div ref={scroller} className="min-h-0 flex-1 overflow-y-auto px-6 pt-6 pb-8">{s.page === "easy" ? <View /> : <div key={s.page} className="mx-auto grid max-w-6xl animate-enter gap-4"><View /></div>}</div>
          {s.job && <div role="status" className="flex shrink-0 items-center gap-3 border-t border-primary/30 bg-raised px-5 py-3 text-[13px]"><LoaderCircle className="size-4 shrink-0 animate-spin text-accent" /><span className="min-w-0 flex-1 truncate">{s.job}</span>{s.page !== "activity" && <Button size="sm" onClick={() => navigate("activity")}>Ver detalle</Button>}<Button size="sm" variant="dangerOutline" onClick={() => run(() => call("cancel"))}>Detener</Button></div>}
        </main>
      </div>
      <Modal open={!!help} onClose={() => patch({ help: null })} title={help?.title}><p className="text-[14px] leading-relaxed">{help?.summary}</p>{!!help?.points?.length && <ul className="mt-3 grid list-disc gap-1.5 pl-5 text-[13.5px] leading-relaxed text-muted">{help.points.map(p => <li key={p}>{p}</li>)}</ul>}{help?.tech && <p className="selectable mt-4 rounded-lg bg-raised px-3 py-2.5 text-[12.5px] text-muted">{help.tech}</p>}</Modal>
      <Modal open={!!s.arch} onClose={() => s.arch?.done("cancel")} title={`¿Qué versión de ${s.arch?.name}?`} footer={<><Button onClick={() => s.arch?.done("x86")}>32 bits</Button><Button variant="primary" onClick={() => s.arch?.done("x64")}>64 bits</Button></>}><p className="text-[13.5px] text-muted">La de 64 bits es para PCs con 4 GB de RAM o más. La de 32 bits, para equipos muy viejos.</p></Modal>
      <Feedback className={cn(s.job && "bottom-18")} />
    </>
  );
}
