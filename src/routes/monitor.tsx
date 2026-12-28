import { createFileRoute } from "@tanstack/react-router";
import { Card, Meter, Page, Sparkline } from "@/components/fx";
import { useSnapshot } from "@/lib/live";

export const Route = createFileRoute("/monitor")({ component: Monitor });

function Monitor() {
  const { s, history, error } = useSnapshot();
  const tile = (label: string, value: string, values: number[], max: number) => (
    <Card>
      <div className="flex items-baseline justify-between">
        <span className="text-sm text-muted-foreground">{label}</span>
        <span className="num text-2xl font-semibold text-foreground">{value}</span>
      </div>
      <Sparkline values={values} max={max} />
    </Card>
  );
  return (
    <Page title="Hardware Monitor" summary="Live readings from this PC, updated every two seconds.">
      {error && <p role="alert" className="text-sm text-warn">{error}</p>}
      {s && (
        <>
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
            {tile("CPU load", `${Math.round(s.cpu)}%`, history.map((h) => h.cpu), 100)}
            {tile("Memory", `${Math.round(s.ram)}%`, history.map((h) => h.ram), 100)}
            {tile("Processes", `${s.processes}`, history.map((h) => h.processes), 500)}
            {tile("Download", `${s.down.toFixed(1)} Mb/s`, history.map((h) => h.down), Math.max(10, ...history.map((h) => h.down)))}
            {tile("Upload", `${s.up.toFixed(1)} Mb/s`, history.map((h) => h.up), Math.max(10, ...history.map((h) => h.up)))}
          </div>
          <Card title="Storage">
            <div className="space-y-4">
              {s.disks.map((d) => <Meter key={d.name} label={d.name} value={Math.round(d.used_percent)} />)}
            </div>
          </Card>
        </>
      )}
    </Page>
  );
}
