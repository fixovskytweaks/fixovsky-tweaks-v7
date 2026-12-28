import { createFileRoute } from "@tanstack/react-router";
import { Card, Page } from "@/components/fx";
import { RestorePointButton } from "@/components/RestorePointButton";

export const Route = createFileRoute("/restore")({ component: Restore });

function Restore() {
  return (
    <Page title="Restore & Backups" summary="To undo a tweak, switch it off in the Tweaks Library.">
      <Card title="Windows restore point">
        <p className="mb-4 text-sm text-muted-foreground">Opens Windows System Protection. Press Create there to save a restore point.</p>
        <RestorePointButton />
      </Card>
    </Page>
  );
}
