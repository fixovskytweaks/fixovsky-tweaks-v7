import { createFileRoute } from "@tanstack/react-router";
import { Card, Page } from "@/components/fx";

export const Route = createFileRoute("/recovery")({ component: Recovery });

const STEPS = [
  ["Windows still starts", ["Undo the last tweak in the app.", "If that fails, search Start for Create a restore point, choose System Restore and pick a point from before the change."]],
  ["Windows will not start", ["Turn the PC off during the Windows logo two or three times until Automatic Repair appears.", "Choose Troubleshoot, Advanced options, then System Restore.", "Or choose Startup Settings, restart and press 4 for Safe Mode, then undo the tweak."]],
  ["Black screen or no internet", ["Start in Safe Mode and undo the tweak, or roll back the graphics or network driver in Device Manager."]],
  ["Nothing appears at all", ["This is usually BIOS or hardware. Follow your motherboard manual to clear CMOS.", "If it still fails, contact the PC or motherboard maker."]],
] as const;

function Recovery() {
  return (
    <Page title="If your PC breaks" summary="Save this page on your phone. You cannot read it on a PC that will not start. If your drive is encrypted, find your BitLocker recovery key now.">
      <div className="grid gap-4 md:grid-cols-2">
        {STEPS.map(([title, steps]) => (
          <Card key={title} title={title}><ol className="list-decimal space-y-2 pl-4 text-sm">{steps.map((s) => <li key={s}>{s}</li>)}</ol></Card>
        ))}
      </div>
    </Page>
  );
}
