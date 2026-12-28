import { createFileRoute, Link } from "@tanstack/react-router";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Card, Page } from "@/components/fx";
import { RestorePointButton } from "@/components/RestorePointButton";
import { useSnapshot } from "@/lib/live";

export const Route = createFileRoute("/")({ component: Dashboard });

interface Info { admin: boolean; cpu: string; gpu: string; ram_gb: number; restore_point: boolean }

function Gauge({ label, value }: { label: string; value?: number }) {
  return (
    <Card>
      <svg viewBox="0 0 120 70" className="mx-auto w-full max-w-56" role="img" aria-label={`${label} ${value ?? "unknown"} percent`}>
        <path d="M10 60a50 50 0 0 1 100 0" fill="none" stroke="var(--hover)" strokeWidth="10" strokeLinecap="round" />
        {!!value && <path d="M10 60a50 50 0 0 1 100 0" fill="none" stroke="var(--primary)" strokeWidth="10" strokeLinecap="round" pathLength={100} strokeDasharray={`${value} 100`} />}
        <text x="60" y="58" textAnchor="middle" fill="var(--foreground)" fontSize="18">{value === undefined ? "…" : `${value}%`}</text>
      </svg>
      <p className="mt-2 text-center text-sm text-muted-foreground">{label}</p>
    </Card>
  );
}

function Dashboard() {
  const { s, error } = useSnapshot();
  const [info, setInfo] = useState<Info>();
  const [failed, setFailed] = useState("");
  const load = () => { invoke<Info>("system_info").then(setInfo).catch((e) => setFailed(String(e))); };
  useEffect(load, []);
  const rows = (list: [string, string | undefined][]) => (
    <dl className="space-y-3 text-sm">{list.map(([k, v]) => (
      <div key={k} className="flex justify-between gap-4"><dt className="text-muted-foreground">{k}</dt><dd className="text-right text-foreground">{info ? v || "Not available" : "…"}</dd></div>
    ))}</dl>
  );
  const disk = s?.disks[0];
  return (
    <Page title="Dashboard" summary="Live readings from this PC." actions={<RestorePointButton />}>
      <p role="alert" className="text-sm text-warn">{error || failed}</p>
      <div className="grid gap-4 md:grid-cols-3">
        <Gauge label="CPU" value={s && Math.round(s.cpu)} />
        <Gauge label="Memory" value={s && Math.round(s.ram)} />
        <Gauge label={disk ? `Storage ${disk.name}` : "Storage"} value={disk && Math.round(disk.used_percent)} />
      </div>
      <div className="grid gap-4 md:grid-cols-2">
        <Card title="Your hardware">{rows([["Processor", info?.cpu], ["Graphics", info?.gpu], ["RAM", info && `${info.ram_gb.toFixed(1)} GB`]])}</Card>
        <Card title="Status" aside={<button onClick={load} className="text-sm text-primary">Check again</button>}>
          {rows([["Administrator", info && (info.admin ? "On" : "Off")], ["Recent restore point", info && (info.restore_point ? "Found" : info.admin ? "None in 24 hours" : "Needs administrator to check")], ["Processes", s && `${s.processes}`]])}
          <Link to="/tweaks" className="mt-4 inline-block text-sm text-primary">Open tweaks</Link>
        </Card>
      </div>
    </Page>
  );
}
