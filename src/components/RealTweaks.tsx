import { useEffect, useState } from "react";
import { Filters } from "./Filters";
import { Badge, Card, Empty, Toggle } from "./fx";
import { DEFAULT_WARNING, WARNINGS } from "@/lib/warnings";
import { applyRealTweak, listRealTweaks, revertRealTweak, type RealTweak } from "@/lib/realTweaks";

// Removed for risk, or offered under Terminal tweaks. Still listed if already on, so it can be undone.
const HIDDEN = ["memory-integrity-off", "gpu-sched", "mpo-off", "game-mode", "game-dvr", "transparency-off", "power-throttling", "system-responsiveness", "network-throttling", "delivery-optimization", "activity-history-off"];
const category = (id: string) =>
  /nagle|tcp|qos|bandwidth/.test(id) ? "Ping" : /usb|controller|startup|timer/.test(id) ? "Delay"
  : /telemetry|advertising|error|diagtrack|activity|suggest|consumer/.test(id) ? "Privacy" : "FPS";

const STATE_LABEL: Record<RealTweak["state"], string> = {
  not_applied: "Off",
  applied: "On",
  partial: "Partly on",
};

export function RealTweaks() {
  const [items, setItems] = useState<RealTweak[] | null>(null);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [busy, setBusy] = useState<string | null>(null);

  const [filter, setFilter] = useState("All");

  useEffect(() => {
    listRealTweaks().then(setItems).catch((e) => setLoadError(String(e)));
  }, []);

  const flip = async (t: RealTweak, on: boolean) => {
    setBusy(t.id);
    try {
      const updated = on ? await applyRealTweak(t.id) : await revertRealTweak(t.id);
      setItems((list) => list?.map((x) => (x.id === t.id ? updated : x)) ?? null);
    } catch (e) {
      setItems((list) => list?.map((x) => (x.id === t.id ? { ...x, error: String(e) } : x)) ?? null);
    } finally {
      setBusy(null);
    }
  };

  if (loadError) {
    return <Empty title="Could not read the tweaks">{loadError}</Empty>;
  }
  if (!items) {
    return <Card><p className="text-sm text-muted-foreground">Reading current settings…</p></Card>;
  }

  return (
    <div className="space-y-5">
      <Filters value={filter} onChange={setFilter} options={["All", "FPS", "Ping", "Delay", "Privacy"]} />
      <ul className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {items.filter((t) => (!HIDDEN.includes(t.id) || t.state !== "not_applied") && (filter === "All" || category(t.id) === filter)).map((t) => (
          <li key={t.id} className="flex items-start justify-between gap-4 rounded-lg border bg-raised p-5">
            <div className="min-w-0">
              <div className="font-medium text-foreground">{t.name}</div>
              <div className="mt-1 text-sm leading-relaxed text-muted-foreground">{t.description}</div>
              <p className="mt-2 text-sm leading-relaxed text-warn">Warning: {WARNINGS[t.id] ?? DEFAULT_WARNING}</p>
              <div className="mt-3 flex flex-wrap gap-2">
                <Badge tone={t.state === "applied" ? "ok" : t.state === "partial" ? "warn" : "default"}>{STATE_LABEL[t.state]}</Badge>
                {t.requires_admin && <Badge>Needs administrator</Badge>}
                {t.needs_restart && <Badge>Takes effect after restart</Badge>}
              </div>
              {t.error && <p role="alert" className="mt-2 text-sm text-warn">{t.error}</p>}
            </div>
            <Toggle
              label={t.name}
              checked={t.state === "applied"}
              onChange={(on) => flip(t, on)}
            />
          </li>
        ))}
      </ul>
      {busy && <p className="mt-2 text-xs text-muted-foreground">Applying…</p>}
    </div>
  );
}
