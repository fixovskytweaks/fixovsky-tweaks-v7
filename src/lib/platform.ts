/** True inside the Tauri desktop app, false in a plain browser preview. */
export const isDesktop = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
