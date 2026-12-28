import { createFileRoute } from "@tanstack/react-router";
import { Card, Page } from "@/components/fx";
import { useStore, type Accent } from "@/lib/store";
import { useState } from "react";
import { Filters } from "@/components/Filters";
import { cn } from "@/lib/utils";

export const Route = createFileRoute("/settings")({
  component: SettingsPage,
});

const ACCENTS: { id: Accent; label: string; swatch: string }[] = [
  { id: "gold", label: "Brass", swatch: "#d4a85a" },
  { id: "ice", label: "Ice", swatch: "#7cc4d8" },
  { id: "blue", label: "Blue", swatch: "#6f9ee8" },
  { id: "green", label: "Green", swatch: "#7fbf8e" },
  { id: "red", label: "Red", swatch: "#e0766b" },
];

function SettingsPage() {
  const s = useStore();
  const [size, setSize] = useState(localStorage.getItem("text-size") ?? "16px");
  const pick = (v: string) => { setSize(v); localStorage.setItem("text-size", v); document.documentElement.style.fontSize = v; };
  return (
    <Page title="Settings" summary="Colour scheme and app settings.">
      <Card title="Accent colour">
        <div className="flex flex-wrap gap-3">
          {ACCENTS.map((a) => (
            <button key={a.id} onClick={() => s.setAccent(a.id)} aria-pressed={s.accent === a.id}
              className={cn("flex items-center gap-2 rounded-md border px-3 py-2 text-sm transition", s.accent === a.id ? "border-primary text-foreground" : "hover:border-line-strong")}>
              <span className="h-4 w-4 rounded-full" style={{ background: a.swatch }} /> {a.label}
            </button>
          ))}
        </div>
      </Card>
      <Card title="Text size">
        <Filters value={size === "16px" ? "Normal" : size === "18px" ? "Large" : "Small"} options={["Small", "Normal", "Large"]}
          onChange={(v) => pick(v === "Small" ? "14px" : v === "Large" ? "18px" : "16px")} />
      </Card>
    </Page>
  );
}
