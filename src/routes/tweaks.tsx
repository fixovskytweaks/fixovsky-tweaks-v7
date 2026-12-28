import { createFileRoute } from "@tanstack/react-router";
import { Page } from "@/components/fx";
import { RestorePointButton } from "@/components/RestorePointButton";
import { RealTweaks } from "@/components/RealTweaks";

export const Route = createFileRoute("/tweaks")({
  component: () => (
    <Page title="Tweaks Library" summary="Real Windows changes. Each one can be turned off again, and the app remembers the values it replaced." actions={<RestorePointButton />}>
      <p className="text-sm text-warn">Create a restore point first. Press Create in the Windows window that opens. Any tweak can behave differently on your PC.</p>
      <RealTweaks />
    </Page>
  ),
});
