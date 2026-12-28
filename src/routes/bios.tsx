import { createFileRoute } from "@tanstack/react-router";
import { Card, Page } from "@/components/fx";

export const Route = createFileRoute("/bios")({ component: Bios });

const TIPS = [
  { name: "Memory profile (XMP or EXPO)", do: "Enable it.", why: "Runs your RAM at its rated speed. If the PC becomes unstable or will not start, turn it off again." },
  { name: "Resizable BAR (Smart Access Memory)", do: "Enable it if your board and graphics card support it.", why: "Can raise FPS in some games. The effect varies." },
  { name: "BIOS version", do: "Update only if your board maker lists a fix you need.", why: "Use the exact file for your board and never cut power during the update." },
  { name: "Fan curve", do: "Raise it if the processor runs hot in games.", why: "Heat makes chips slow down, which shows up as stutter." },
  { name: "Secure Boot and TPM", do: "Leave them on.", why: "They protect your PC, and some anti-cheat systems require them." },
  { name: "Monitor refresh rate (in Windows)", do: "Settings, System, Display, Advanced display: pick the highest rate.", why: "This is often the biggest delay improvement and needs no BIOS change." },
];

function Bios() {
  return (
    <Page title="BIOS Guide" summary="The app cannot change these. Restart and press Delete or F2 to open your BIOS. Names differ between boards, so check your manual.">
      <p role="alert" className="rounded-lg border border-warn/40 p-5 text-sm text-warn">Warning: a wrong BIOS setting can stop your PC starting, and a failed BIOS update can brick the motherboard. Change one thing at a time and note the old value.</p>
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {TIPS.map((t) => (
          <Card key={t.name} title={t.name}>
            <p className="font-medium text-foreground">{t.do}</p>
            <p className="mt-2 text-sm leading-relaxed text-muted-foreground">{t.why}</p>
          </Card>
        ))}
      </div>
    </Page>
  );
}
