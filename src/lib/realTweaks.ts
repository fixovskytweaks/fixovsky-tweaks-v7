import { invoke } from "@tauri-apps/api/core";

export type TweakState = "not_applied" | "applied" | "partial";

export interface RealTweak {
  id: string;
  name: string;
  description: string;
  requires_admin: boolean;
  needs_restart: boolean;
  state: TweakState;
  error: string | null;
}

/** Only call these inside the desktop app. Each one rejects with a plain-English message on failure. */
export const listRealTweaks = () => invoke<RealTweak[]>("list_tweaks");
export const applyRealTweak = (id: string) => invoke<RealTweak>("apply_tweak", { id });
export const revertRealTweak = (id: string) => invoke<RealTweak>("revert_tweak", { id });

/** Opens Windows' System Protection dialog. The user presses Create there. */
export const openRestorePointDialog = () => invoke<void>("open_restore_point_dialog");
