import { Check, CircleHelp, HardDrive, TriangleAlert, X } from "lucide-react";
import { cn } from "./kit/lib";
import { Note } from "./parts";
import { state, type Sheet } from "./store";

export const Warnings = ({ list }: { list: string[] }) => list.length > 0 && <div className="grid gap-2 rounded-xl border border-warn/30 bg-warn/8 p-4">{list.map(w => <Note key={w} icon={TriangleAlert}>{w}</Note>)}</div>;

/** Discos y particiones tal como los va a mostrar el instalador, con lo que se borra y lo que no. */
export function DiskTable({ sheet }: { sheet: Sheet }) {
  return <div className="grid gap-3">{sheet.disks.filter(d => !d.usb).map(d => (
    <section key={d.number} className="overflow-hidden rounded-xl border bg-surface">
      <header className="flex items-center gap-2.5 px-4 py-2.5 text-[13px]"><HardDrive className="size-4 text-accent" /><strong className="font-semibold">Unidad {d.number}</strong><span className="min-w-0 flex-1 truncate text-muted">{d.name}</span><span className="text-muted">{d.sizeText}</span></header>
      {d.parts.map(p => <div key={p.number} className="flex items-center gap-3 border-t px-4 py-2 text-[13.5px]"><span className="min-w-0 flex-1 truncate font-medium">{p.name}{p.letter && <span className="font-normal text-muted"> ({p.letter}:)</span>}</span><span className="text-muted tabular-nums">{p.sizeText}</span><span className={cn("w-24 text-right font-medium", p.delete ? "text-warn" : "text-ok")}>{p.delete ? "Se borra" : "No tocar"}</span></div>)}
    </section>
  ))}</div>;
}

export function Requirements({ sheet }: { sheet: Sheet }) {
  return <div className="grid gap-x-6 gap-y-1.5 text-[13px] md:grid-cols-2">{sheet.checks.map(c => { const Icon = c.ok ? Check : c.ok === false ? X : CircleHelp; return <div key={c.name} className="flex items-center gap-2"><Icon className={cn("size-4 shrink-0", c.ok ? "text-ok" : "text-warn")} /><span className="font-medium">{c.name}</span><span className="truncate text-muted">{c.detail}{c.ok === null && " (sin confirmar)"}</span></div>; })}</div>;
}

export const Qr = ({ svg, label }: { svg: string; label: string }) => <div role="img" aria-label={label} className="size-44 shrink-0 rounded-lg bg-white p-1.5 [&_svg]:size-full" dangerouslySetInnerHTML={{ __html: svg }} />;

/** Particiones que tenían que quedar y ya no aparecen. null: el plan no traía la ficha. */
export function missingAfterFormat() {
  const sheet = state.wizard?.plan?.sheet, now = state.hardware?.volumes;
  if (!sheet || !now) return null;
  const kept = sheet.disks.filter(d => !d.usb).flatMap(d => d.parts).filter(p => !p.delete && p.letter);
  // El volumen mide un poco menos que la partición que lo contiene.
  const gone = kept.filter(p => !now.some(v => (v.label ?? "") === p.label && Math.abs(v.size - p.size) < p.size * 0.02));
  return { kept, gone };
}
