import type { ButtonHTMLAttributes, ReactNode } from "react";
import { cn } from "@/lib/utils";

export function Page({ title, summary, actions, children }: { title: string; summary: string; actions?: ReactNode; children: ReactNode }) {
  return (
    <div className="mx-auto w-full max-w-6xl space-y-8 px-5 py-8 md:px-12 md:py-12">
      <header className="flex flex-col gap-5 border-b pb-7 md:flex-row md:items-end md:justify-between">
        <div>
          <h1 className="text-3xl font-semibold md:text-4xl">{title}</h1>
          <p className="mt-2 max-w-xl leading-relaxed text-muted-foreground">{summary}</p>
        </div>
        {actions && <div className="flex flex-wrap gap-2">{actions}</div>}
      </header>
      {children}
    </div>
  );
}

export function Card({ title, aside, children, className }: { title?: string; aside?: ReactNode; children: ReactNode; className?: string }) {
  return (
    <section className={cn("rounded-2xl bg-raised p-6", className)}>
      {title && (
        <div className="mb-6 flex items-center justify-between gap-2">
          <h2 className="text-lg font-semibold">{title}</h2>
          {aside}
        </div>
      )}
      {children}
    </section>
  );
}

type Variant = "primary" | "secondary" | "quiet" | "danger";
const V: Record<Variant, string> = {
  primary: "bg-primary text-primary-foreground hover:brightness-110 glow",
  secondary: "border border-line-strong bg-hover text-foreground hover:border-primary",
  quiet: "text-body hover:bg-hover hover:text-foreground",
  danger: "border border-destructive/50 text-destructive hover:bg-destructive hover:text-destructive-foreground",
};
export function Btn({ variant = "primary", className, ...rest }: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: Variant }) {
  return <button className={cn("inline-flex items-center justify-center gap-2 rounded-md px-5 py-2.5 text-sm font-semibold transition-colors disabled:cursor-not-allowed disabled:opacity-50", V[variant], className)} {...rest} />;
}

export function Badge({ tone = "default", children }: { tone?: "default" | "ok" | "warn" | "accent"; children: ReactNode }) {
  const t = { default: "border-border text-muted-foreground", ok: "border-ok/40 text-ok", warn: "border-warn/40 text-warn", accent: "border-primary/50 text-primary" }[tone];
  return <span className={cn("inline-flex items-center rounded border px-2 py-1 text-xs font-medium", t)}>{children}</span>;
}

export function Toggle({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button type="button" role="switch" aria-checked={checked} aria-label={label} onClick={() => onChange(!checked)}
      className={cn("relative h-6 w-11 shrink-0 rounded-full border transition", checked ? "border-primary bg-primary" : "border-line-strong bg-void")}>
      <span className={cn("absolute top-0.5 h-4 w-4 rounded-full transition-all", checked ? "left-6 bg-primary-foreground" : "left-0.5 bg-muted-foreground")} />
    </button>
  );
}

export function Meter({ label, value, unit = "%", max = 100 }: { label: string; value: number; unit?: string; max?: number }) {
  const pct = Math.max(0, Math.min(100, (value / max) * 100));
  return (
    <div className="space-y-2.5">
      <div className="flex justify-between text-sm"><span>{label}</span><span className="num text-foreground">{value}{unit}</span></div>
      <div className="relative h-2.5 overflow-hidden rounded-sm bg-void" role="meter" aria-label={label} aria-valuemin={0} aria-valuemax={max} aria-valuenow={value}>
        <div className="h-full fill-gradient transition-all duration-700" style={{ width: `${pct}%` }} />
        <div aria-hidden className="absolute inset-0 bg-[repeating-linear-gradient(90deg,transparent_0_6px,var(--raised)_6px_8px)]" />
      </div>
    </div>
  );
}

export function Sparkline({ values, max = 100 }: { values: number[]; max?: number }) {
  const w = 200, h = 48;
  const pts = values.map((v, i) => `${(i / (values.length - 1)) * w},${h - (Math.min(v, max) / max) * h}`).join(" ");
  return (
    <svg viewBox={`0 0 ${w} ${h}`} className="h-12 w-full" preserveAspectRatio="none" aria-hidden>
      <polyline points={pts} fill="none" stroke="var(--pulse)" strokeWidth="2" vectorEffect="non-scaling-stroke" />
    </svg>
  );
}

export function Empty({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="rounded-md border border-dashed p-6 text-center">
      <strong className="text-foreground">{title}</strong>
      {children && <p className="mt-1 text-sm text-muted-foreground">{children}</p>}
    </div>
  );
}

export function timeAgo(d: number) {
  const s = Math.round((Date.now() - d) / 1000);
  if (s < 60) return "just now";
  if (s < 3600) return `${Math.round(s / 60)} min ago`;
  if (s < 86400) return `${Math.round(s / 3600)} h ago`;
  return new Date(d).toLocaleDateString();
}
