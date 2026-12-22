import { Check, CircleHelp, Folder, Search, ShieldAlert, X, type LucideIcon } from "lucide-react";
import { useEffect, useRef, type ReactNode } from "react";
import { relaunchAdmin, run, toggle, toggleMany } from "./actions";
import { osIcon } from "./icons";
import { cn, num } from "./kit/lib";
import { Button, Card, Empty, Input, Loading, Tag } from "./kit/ui";
import { patch, sets, state, type Group } from "./store";

/** Logo de un programa (PNG o SVG propio) o un ícono genérico. */
export function Mark({ art, icon: Icon = Folder, className }: { art?: string | null; icon?: LucideIcon; className?: string }) {
  const box = cn("grid size-8 shrink-0 place-items-center overflow-hidden rounded-lg bg-raised text-muted [&_img]:size-6 [&_svg]:size-4.5", className);
  if (art?.startsWith("svg:")) return <span aria-hidden className={cn(box, "[&_.os-svg]:size-6")} dangerouslySetInnerHTML={{ __html: osIcon(art.slice(4)) }} />;
  return <span aria-hidden className={box}>{art ? <img src={`/icons/${art}.png`} alt="" /> : <Icon />}</span>;
}
export const Path = ({ children }: { children?: ReactNode }) => <span className="selectable text-[12.5px] break-all text-muted">{children}</span>;
export const Help = ({ id, label, desc = "" }: { id: string; label: string; desc?: string }) => (
  <button type="button" aria-label={`Qué hace ${label}`} title="Qué hace" className="grid size-6 shrink-0 place-items-center rounded-md text-subtle hover:bg-hover hover:text-fg" onClick={e => { e.preventDefault(); e.stopPropagation(); patch({ help: { key: id, title: label, desc } }); }}><CircleHelp className="size-3.5" /></button>
);
export const Link = ({ children, onClick }: { children: ReactNode; onClick: () => void }) => <button type="button" className="font-medium text-accent hover:underline" onClick={onClick}>{children}</button>;
export function Head({ title, detail, children }: { title: string; detail: ReactNode; children?: ReactNode }) {
  return <div className="flex flex-wrap items-end justify-between gap-3"><div className="max-w-2xl"><h1 className="text-xl font-semibold">{title}</h1><p className="mt-0.5 text-[13px] text-muted">{detail}</p></div><div className="flex flex-wrap items-center gap-2">{children}</div></div>;
}
export function AdminNotice({ children }: { children: ReactNode }) {
  if (state.local?.admin !== false) return null;
  return <div className="flex items-center gap-3 rounded-xl border border-warn/30 bg-warn/8 px-4 py-3 text-[13px]"><ShieldAlert className="size-4.5 shrink-0 text-warn" /><p className="flex-1">{children}</p><Button size="sm" disabled={state.busy} onClick={() => run(relaunchAdmin)}>Abrir como administrador</Button></div>;
}
export function PathBox({ title, path, icon: Icon = Folder, hint = "Sin elegir", action }: { title: string; path?: string | null; icon?: LucideIcon; hint?: string; action?: ReactNode }) {
  return <div className="flex items-center gap-3 rounded-xl border bg-surface px-4 py-3"><Icon className="size-5 shrink-0 text-accent" /><div className="min-w-0 flex-1"><div className="text-[13.5px] font-medium">{title}</div>{path ? <Path>{path}</Path> : <span className="text-[12.5px] text-warn">{hint}</span>}</div>{action}</div>;
}
export function Chips({ items, value, onChange }: { items: { id: string; label: string; count?: number }[]; value?: string; onChange: (id: string) => void }) {
  return <div className="flex flex-wrap gap-1.5">{items.map(i => <button key={i.id} type="button" aria-pressed={value === undefined ? undefined : i.id === value} onClick={() => onChange(i.id)} className={cn("flex h-7.5 items-center gap-1.5 rounded-lg border px-2.5 text-[12.5px] text-muted transition-colors hover:bg-hover hover:text-fg", i.id === value && "border-primary/50 bg-primary/14 text-fg")}>{i.label}{i.count != null && <span className="text-subtle tabular-nums">{num(i.count)}</span>}</button>)}</div>;
}
export function SearchBox({ value, onChange, label }: { value: string; onChange: (v: string) => void; label: string }) {
  return <div className="relative w-72"><Search className="pointer-events-none absolute top-2.5 left-3 size-4 text-subtle" /><Input data-search className="pr-9 pl-9" aria-label={label} placeholder={label} value={value} onChange={e => onChange(e.target.value)} />{value && <Button size="icon" variant="ghost" className="absolute top-0.5 right-0.5" aria-label="Limpiar búsqueda" onClick={() => onChange("")}><X /></Button>}</div>;
}

export type Row = { id: string; label: string; cells: ReactNode[]; disabled?: boolean };
/** Tabla con casillas: tocar la fila la marca y la casilla de arriba marca todo lo visible. */
export function PickTable({ group, head, rows, empty, loading }: { group: Group; head: string[]; rows: Row[]; empty: string; loading?: boolean }) {
  const box = useRef<HTMLInputElement>(null);
  const usable = rows.filter(r => !r.disabled);
  const on = usable.filter(r => sets[group].has(r.id)).length;
  useEffect(() => { if (box.current) box.current.indeterminate = on > 0 && on < usable.length; });
  if (loading) return <Card><Loading /></Card>;
  if (!rows.length) return <Card><Empty>{empty}</Empty></Card>;
  return (
    <div className="overflow-hidden rounded-xl border bg-surface">
      <table className="w-full text-left text-[13px] [&_td]:border-t [&_td]:px-3 [&_td]:py-2.5">
        <thead className="text-[12px] text-subtle"><tr><th className="w-10 py-2.5 pl-4"><input ref={box} type="checkbox" className="block size-4" aria-label="Marcar todos los visibles" disabled={!usable.length} checked={usable.length > 0 && on === usable.length} onChange={e => toggleMany(group, usable.map(r => r.id), e.target.checked)} /></th>{head.map((h, i) => <th key={i} className="px-3 py-2.5 font-medium">{h}</th>)}</tr></thead>
        <tbody>{rows.map(r => (
          <tr key={r.id} className={cn(r.disabled ? "opacity-55" : "cursor-pointer hover:bg-raised/60")} onClick={e => { if (!r.disabled && !(e.target as Element).closest("button, input, a")) toggle(group, r.id); }}>
            <td className="pl-4!"><input type="checkbox" className="block size-4" aria-label={r.label} disabled={r.disabled} checked={sets[group].has(r.id)} onChange={e => toggle(group, r.id, e.target.checked)} /></td>
            {r.cells.map((c, i) => <td key={i}>{c}</td>)}
          </tr>
        ))}</tbody>
      </table>
    </div>
  );
}
export const Name = ({ label, sub, mark }: { label: string; sub?: ReactNode; mark?: ReactNode }) => <div className="flex min-w-0 items-center gap-3">{mark}<div className="min-w-0"><div className="font-medium">{label}</div>{sub && <div className="text-[12px] text-subtle">{sub}</div>}</div></div>;

/** Barra fija de abajo: cuántos hay marcados y qué hacer con ellos. */
export function SelectionBar({ group, children }: { group: Group; children: ReactNode }) {
  const n = sets[group].size;
  return <div className="sticky bottom-0 z-20 -mx-1 flex flex-wrap items-center gap-3 rounded-xl border border-line-strong bg-raised px-4 py-2.5 shadow-lg"><span className="text-[13px] font-medium tabular-nums">{num(n)} {n === 1 ? "marcado" : "marcados"}</span>{n > 0 && <Button size="sm" variant="ghost" onClick={() => { sets[group].clear(); patch({}); }}>Limpiar</Button>}<div className="ml-auto flex flex-wrap gap-2">{children}</div></div>;
}
export const Job = ({ group, ready = true, primary, icon: Icon, onClick, children }: { group: Group; ready?: boolean; primary?: boolean; icon: LucideIcon; onClick: () => unknown; children: ReactNode }) => (
  <Button variant={primary ? "primary" : "outline"} icon={<Icon />} disabled={!ready || state.busy || !sets[group].size} onClick={() => run(onClick)}>{children}</Button>
);

/** Tarjetas con casilla para ajustes y librerías. */
export function OptionCards({ group, items }: { group: Group; items: { id: string; label: string; description: string; help: string; tags?: ReactNode; disabled?: boolean }[] }) {
  return <div className="grid gap-2.5 lg:grid-cols-2">{items.map(i => (
    <label key={i.id} className={cn("flex cursor-pointer items-start gap-3 rounded-xl border bg-surface p-3.5 transition-colors hover:bg-raised/60 has-checked:border-primary/50 has-checked:bg-primary/8", i.disabled && "opacity-60")}>
      <input type="checkbox" className="mt-0.5 size-4 shrink-0" aria-label={i.label} disabled={i.disabled} checked={sets[group].has(i.id)} onChange={e => toggle(group, i.id, e.target.checked)} />
      <span className="min-w-0 flex-1"><span className="block text-[13.5px] font-medium">{i.label}</span><span className="mt-0.5 block text-[12.5px] leading-snug text-muted">{i.description}</span>{i.tags && <span className="mt-2 flex flex-wrap gap-1.5">{i.tags}</span>}</span>
      <Help id={i.help} label={i.label} desc={i.description} />
    </label>
  ))}</div>;
}

// ── Piezas del asistente ────────────────────────────────────────────────────
const CHOICE = "flex w-full items-center gap-3.5 rounded-xl border bg-surface p-4 text-left transition-colors hover:bg-raised/70 disabled:opacity-50";
export function Choice({ on, multi, icon, title, text, onClick, disabled }: { on: boolean; multi?: boolean; icon: ReactNode; title: string; text?: ReactNode; onClick: () => void; disabled?: boolean }) {
  return (
    <button type="button" role={multi ? "checkbox" : "radio"} aria-checked={on} aria-label={title} disabled={disabled} onClick={onClick} className={cn(CHOICE, on && "border-primary/60 bg-primary/10 hover:bg-primary/14")}>
      <span aria-hidden className={cn("grid size-9 shrink-0 place-items-center text-muted [&_.os-svg]:size-8 [&_svg]:size-5.5", on && "text-accent")}>{icon}</span>
      <span className="min-w-0 flex-1"><span className="block text-[14.5px] font-semibold">{title}</span>{text && <span className="mt-0.5 block text-[13px] leading-snug text-muted">{text}</span>}</span>
      <span aria-hidden className={cn("grid size-5 shrink-0 place-items-center border border-line-strong [&_svg]:size-3.5", multi ? "rounded-md" : "rounded-full", on && "border-primary bg-primary text-on-primary")}>{on && <Check strokeWidth={3} />}</span>
    </button>
  );
}
export type PickItem = { id: string; title: string; sub?: ReactNode; mark: ReactNode; group: string; disabled?: boolean };
export function PickGroups({ items, isOn, onPick }: { items: PickItem[]; isOn: (id: string) => boolean; onPick: (ids: string[], on: boolean) => void }) {
  const groups = [...Map.groupBy(items, i => i.group)];
  return <div className="grid gap-4">{groups.map(([name, list]) => {
    const usable = list.filter(i => !i.disabled), on = usable.filter(i => isOn(i.id)).length, all = on === usable.length;
    return (
      <section key={name}>
        <header className="mb-2 flex items-center gap-2.5 text-[13px]"><strong className="font-semibold">{name}</strong><span className="text-subtle tabular-nums">{on} de {list.length}</span><span className="ml-auto"><Link onClick={() => onPick(usable.map(i => i.id), !all)}>{all ? "Desmarcar" : "Marcar todo"}</Link></span></header>
        <div className="grid gap-1.5 md:grid-cols-2">{list.map(i => { const active = isOn(i.id); return (
          <button key={i.id} type="button" role="checkbox" aria-checked={active} aria-label={i.title} disabled={i.disabled} onClick={() => onPick([i.id], !active)} className={cn("flex items-center gap-3 rounded-lg border bg-surface px-3 py-2.5 text-left transition-colors hover:bg-raised/70 disabled:opacity-55", active && "border-primary/45 bg-primary/8")}>
            <span aria-hidden className={cn("grid size-4.5 shrink-0 place-items-center rounded border border-line-strong [&_svg]:size-3", active && "border-primary bg-primary text-on-primary")}>{active && <Check strokeWidth={3} />}</span>{i.mark}
            <span className="min-w-0 flex-1"><span className="block truncate text-[13.5px] font-medium">{i.title}</span>{i.sub && <span className="block text-[12px] leading-snug break-words text-subtle">{i.sub}</span>}</span>
          </button>); })}</div>
      </section>);
  })}</div>;
}
export const Note = ({ icon: Icon, children }: { icon: LucideIcon; children: ReactNode }) => <p className="flex items-start gap-2.5 text-[13px] leading-snug text-muted"><Icon className="mt-px size-4 shrink-0" /><span>{children}</span></p>;
export const Bad = ({ children }: { children: ReactNode }) => <Tag tone="warn">{children}</Tag>;
