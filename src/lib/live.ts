import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export interface Snapshot { cpu: number; ram: number; processes: number; down: number; up: number; disks: { name: string; used_percent: number }[] }

/** Real readings from the Rust backend, refreshed every two seconds. */
export function useSnapshot() {
  const [history, setHistory] = useState<Snapshot[]>([]);
  const [error, setError] = useState("");
  useEffect(() => {
    let timer: number;
    let stopped = false;
    const read = async () => {
      try {
        const next = await invoke<Snapshot>("system_snapshot");
        if (stopped) return;
        setError("");
        setHistory((h) => [...h.slice(-29), next]);
      } catch (e) {
        setError(String(e));
      }
      if (!stopped) timer = window.setTimeout(read, 2000);
    };
    read();
    return () => { stopped = true; window.clearTimeout(timer); };
  }, []);
  return { s: history[history.length - 1], history, error };
}
