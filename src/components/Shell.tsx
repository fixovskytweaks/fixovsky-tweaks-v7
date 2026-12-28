import type { ReactNode } from "react";
import { Link } from "@tanstack/react-router";
import { Activity, CircuitBoard, Cpu, LayoutDashboard, RotateCcw, Settings, Gamepad2, Terminal, LifeBuoy } from "lucide-react";

const ITEMS = [
  { to: "/", label: "Dashboard", icon: LayoutDashboard },
  { to: "/tweaks", label: "Tweaks Library", icon: Cpu },
  { to: "/fortnite", label: "Fortnite", icon: Gamepad2 },
  { to: "/terminal", label: "Terminal tweaks", icon: Terminal },
  { to: "/monitor", label: "Hardware Monitor", icon: Activity },
  { to: "/bios", label: "BIOS Guide", icon: CircuitBoard },
  { to: "/restore", label: "Restore & Backups", icon: RotateCcw },
  { to: "/recovery", label: "If your PC breaks", icon: LifeBuoy },
  { to: "/settings", label: "Settings", icon: Settings },
] as const;

const linkCls = "flex shrink-0 items-center gap-3 rounded-md px-3.5 py-3 text-sm font-medium text-muted-foreground transition-colors hover:bg-hover hover:text-foreground";
const activeCls = "bg-hover text-foreground shadow-[inset_2px_0_0_var(--primary)] [&>svg]:text-primary";

export function Shell({ children }: { children: ReactNode }) {
  return (
    <div className="min-h-screen md:grid md:grid-cols-[256px_1fr]">
      <nav aria-label="Main" className="sticky top-0 z-20 border-b bg-void md:flex md:h-screen md:flex-col md:overflow-y-auto md:border-r md:border-b-0">
        <div className="flex items-center gap-2 px-4 pt-4 pb-2 font-display text-lg font-bold text-foreground md:px-5 md:pt-6 md:pb-6">
          <svg width="26" height="26" viewBox="0 0 26 26" className="text-primary" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden>
            <rect x="6" y="6" width="14" height="14" rx="2" />
            <path d="M10 6V2M16 6V2M10 24v-4M16 24v-4M6 10H2M6 16H2M24 10h-4M24 16h-4" />
          </svg>
          Fixovsky Tweaks
        </div>
        <div className="flex gap-1 overflow-x-auto px-2 pb-2 md:flex-1 md:flex-col md:gap-1.5 md:px-4">
          {ITEMS.map(({ to, label, icon: Icon }) => (
            <Link key={to} to={to} className={to === "/settings" ? `${linkCls} md:mt-auto` : linkCls} activeProps={{ className: activeCls }} activeOptions={{ exact: to === "/" }}>
              <Icon size={18} aria-hidden /> {label}
            </Link>
          ))}
        </div>
      </nav>
      <div className="min-w-0">
        <main>{children}</main>
      </div>
    </div>
  );
}
