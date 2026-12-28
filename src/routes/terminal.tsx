import { createFileRoute } from "@tanstack/react-router";
import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { Btn, Page } from "@/components/fx";
import { Filters } from "@/components/Filters";
import { RestorePointButton } from "@/components/RestorePointButton";

export const Route = createFileRoute("/terminal")({ component: Terminal });

interface T { pack: string; id: string; name: string; info: string; admin: boolean; restart: boolean; command: string }
const PACKS: Record<string, string> = { fps: "FPS", delay: "Delay", network: "Ping", privacy: "Privacy" };

function Terminal() {
  const [items, setItems] = useState<T[]>([]);
  const [filter, setFilter] = useState("All");
  const [out, setOut] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState("");
  useEffect(() => { invoke<T[]>("list_terminal").then(setItems).catch((e) => setOut({ page: String(e) })); }, []);
  const run = async (id: string, revert: boolean) => {
    setBusy(id);
    const text = await invoke<string>("run_terminal", { id, revert }).then((r) => r || "Done.").catch(String);
    setOut((o) => ({ ...o, [id]: text }));
    setBusy("");
  };
  return (
    <Page title="Terminal tweaks" summary="PowerShell tweaks. Read the command before you run it. Changes need a restore point from the last 24 hours." actions={<RestorePointButton />}>
      <Filters value={filter} onChange={setFilter} options={["All", ...Object.values(PACKS)]} />
      <p role="status" className="text-sm text-warn">{out.page}</p>
      <ul className="space-y-3">
        {items.filter((t) => filter === "All" || PACKS[t.pack] === filter).map((t) => (
          <li key={t.id} className="rounded-xl bg-raised p-5">
            <div className="flex flex-wrap items-center justify-between gap-3">
              <div>
                <div className="font-medium text-foreground">{t.name}</div>
                <p className="text-sm text-muted-foreground">{t.info}{t.admin && " Needs administrator."}{t.restart && " Restart or sign out afterwards."}</p>
                {t.id.match(/ethernet|interrupt|flow|dns/) && <p className="text-sm text-warn">Warning: can cut your internet connection. Press Undo if it does.</p>}
              </div>
              <div className="flex gap-2">
                <Btn onClick={() => !busy && run(t.id, false)}>{busy === t.id ? "Running…" : "Run"}</Btn>
                {!["ping-test", "flush-dns"].includes(t.id) && <Btn onClick={() => !busy && run(t.id, true)}>Undo</Btn>}
              </div>
            </div>
            <details className="mt-2 text-sm text-muted-foreground"><summary className="cursor-pointer">Show command</summary><pre className="mt-2 overflow-x-auto text-xs">{t.command}</pre></details>
            {out[t.id] && <pre role="status" className="mt-2 whitespace-pre-wrap text-xs text-body">{out[t.id]}</pre>}
          </li>
        ))}
      </ul>
    </Page>
  );
}
