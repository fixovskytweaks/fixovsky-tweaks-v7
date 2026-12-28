import { useState } from "react";
import { Btn } from "./fx";
import { openRestorePointDialog } from "@/lib/realTweaks";

export function RestorePointButton() {
  const [error, setError] = useState("");
  return (
    <div>
      <Btn onClick={() => openRestorePointDialog().catch((e) => setError(String(e)))}>Create restore point</Btn>
      {error && <p role="alert" className="mt-2 text-sm text-warn">{error}</p>}
    </div>
  );
}
