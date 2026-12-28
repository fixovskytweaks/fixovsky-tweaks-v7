# Tweak research notes

Sources compared: SpeedGuide TCP Optimizer and its Gaming Tweaks article, Chris Titus WinUtil
(tweaks.json), Leatrix Latency Fix (via SpeedGuide forum and ghacks), community myth lists
(Blur Busters forum, NoelJacob/GAMING-TWEAKS), and Microsoft's documented policies.

## Added (registry DWORD, reversible)
network-throttling, tcp-ack-delay, update-bandwidth-limit, qos-reserve, mpo-off,
memory-integrity-off, global-timer-resolution, games-gpu-priority, startup-delay,
transparency-off, widgets-off, consumer-features-off, activity-history-off, no-forced-restart.

## Honest caveats found
- Nagle / TcpAckFrequency / TcpDelAckTicks only affect TCP. Most modern shooters use UDP, so no change there.
- Many registry "latency" tweaks target Windows 7/8 behaviour and may be ignored on Windows 11.
- Game boosters and registry packs usually give single-digit percentage gains. Turning off VBS / Memory
  integrity is the largest documented FPS change, and it costs security.

## Skipped on purpose
- Win32PrioritySeparation 0x26: equals the Windows client default.
- DisableWriteCombining, DisablePagingExecutive, mouse queue sizes: listed as myths or no measured effect.
- Disabling HPET, SMT, Spectre mitigations, Defender: not registry-safe or not worth the risk.
- LargeSystemCache=0: already the default.

## Needs new backend code (not DWORD registry values)
1. String registry values: mouse acceleration off (MouseSpeed/MouseThreshold1/2),
   MMCSS Games "Scheduling Category"="High" and "SFIO Priority"="High", windowed-game optimizations.
2. netsh / PowerShell: ECN, RSC off, LSO off, RSS, congestion provider (CTCP), DNS servers.
3. powercfg: high-performance plan, core parking, USB selective suspend.
4. Per-adapter driver properties: interrupt moderation, flow control, DMA coalescing, adapter power saving.

## MizTweaks (paid packs)
Only marketing descriptions are public: network registry files, telemetry and network data collection
reduction, power settings, debloated Discord, NVIDIA settings, keyboard/mouse and controller tweaks,
background service tuning. The actual files are paid and were not copied. Equivalent public-knowledge
tweaks were added instead: telemetry-minimum, advertising-id-off, error-reporting-off.
