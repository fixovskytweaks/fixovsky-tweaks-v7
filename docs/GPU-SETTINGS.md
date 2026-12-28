# NVIDIA and AMD settings (research notes)

These are driver or in-game settings, not stable registry values, so the app does not change them yet.
Sources are mostly guide sites that agree with each other; few contain real measurements.
Treat the numbers they quote (for example "10-30 ms") as unverified.

## NVIDIA
- Reflex (in the game's own menu): best latency option where a game offers it. Do not stack it with the
  driver's Low Latency Mode; use Reflex and leave the driver setting off for that game.
- Low Latency Mode: On, or Ultra when GPU-bound, only for games without Reflex.
- Power management mode: Prefer maximum performance, set per game rather than globally (keeps clocks steady,
  costs idle power and heat; on laptops it only matters when plugged in).
- V-Sync off, or G-SYNC with V-Sync on and an FPS cap a few below the refresh rate.
- Texture filtering quality: High performance (small gain).

## AMD
- Anti-Lag / Anti-Lag 2: AMD's Reflex equivalent. Prefer the in-game Anti-Lag 2 where supported. Older
  injected Anti-Lag versions can conflict with anti-cheat, so check the game first.
- Radeon Chill and Radeon Boost: off for competitive play (both vary frame rate or resolution).
- Enhanced Sync: off if you have FreeSync; test before keeping it.
- Wait for Vertical Refresh: off. Frame Rate Target Control a few below the refresh rate.
- Texture filtering quality: Performance.
- One AMD community poster found Anti-Lag felt worse in their games, so test rather than assume.

## Why these are not registry tweaks
Driver settings live in vendor profile stores (NVIDIA DRS, AMD Adrenalin), and the old per-GPU registry
keys (PerfLevelSrc, EnableUlps and similar) sit under a GPU index that changes between machines and are
undocumented. Setting them blindly can break a driver. A safe version needs a backend that talks to the
vendor APIs (NVAPI for NVIDIA). AMD has no equivalent public settings API.
