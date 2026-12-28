//! Registry tweak logic: what each tweak changes, how the previous values are
//! saved, and how a tweak is applied or reverted.
//!
//! Contains no Windows calls. The registry is reached only through the
//! `Registry` trait, so this crate is tested on any machine.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ADMIN_MESSAGE: &str = "Administrator rights are needed for this tweak. Close Fixovsky Tweaks, right-click it, choose Run as administrator, then try again.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Hive {
    #[serde(rename = "HKCU")]
    Hkcu,
    #[serde(rename = "HKLM")]
    Hklm,
}

/// One DWORD value a tweak sets.
#[derive(Debug, Clone, Copy)]
pub struct ValueSpec {
    pub hive: Hive,
    /// Key path. `{guid}` is replaced with each active adapter's key name when `per_interface` is set.
    pub path: &'static str,
    pub name: &'static str,
    pub target: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct TweakDef {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub requires_admin: bool,
    pub needs_restart: bool,
    pub per_interface: bool,
    pub values: &'static [ValueSpec],
}

pub const CATALOG: &[TweakDef] = &[
    TweakDef {
        id: "usb-suspend-off",
        name: "Keep USB devices awake",
        description: "Stops USB ports sleeping, which can prevent a mouse or keyboard pausing as it wakes. Some drivers ignore it.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hklm, path: r"SYSTEM\CurrentControlSet\Services\USB", name: "DisableSelectiveSuspend", target: 1 }],
    },
    TweakDef {
        id: "edge-boost-off",
        name: "Stop Edge preloading",
        description: "Stops Microsoft Edge loading processes before you open it. Edge will say some settings are managed.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hklm, path: r"SOFTWARE\Policies\Microsoft\Edge", name: "StartupBoostEnabled", target: 0 }],
    },
    TweakDef {
        id: "edge-background-off",
        name: "Close Edge fully",
        description: "Stops Edge extensions and apps running after you close the browser.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hklm, path: r"SOFTWARE\Policies\Microsoft\Edge", name: "BackgroundModeEnabled", target: 0 }],
    },
    TweakDef {
        id: "svc-maps",
        name: "Maps service on demand",
        description: "Stops the offline maps service starting with Windows. It can still start when an app asks for it. Small effect.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hklm, path: r"SYSTEM\CurrentControlSet\Services\MapsBroker", name: "Start", target: 3 }],
    },
    TweakDef {
        id: "svc-diagtrack",
        name: "Turn off telemetry service",
        description: "Disables the Connected User Experiences and Telemetry service, so one less background service runs. Some diagnostic and feedback features stop working.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hklm, path: r"SYSTEM\CurrentControlSet\Services\DiagTrack", name: "Start", target: 4 }],
    },
    TweakDef {
        id: "svc-retail",
        name: "Retail demo service on demand",
        description: "Keeps the shop display demo service from starting by itself. It is normally idle, so expect no FPS change.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hklm, path: r"SYSTEM\CurrentControlSet\Services\RetailDemo", name: "Start", target: 3 }],
    },
    TweakDef {
        id: "background-apps-off",
        name: "Limit background apps",
        description: "Asks Windows not to run Store apps in the background. Their notifications may stop, and newer Windows versions may ignore it for some apps.",
        requires_admin: false,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hkcu, path: r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications", name: "GlobalUserDisabled", target: 1 }],
    },
    TweakDef {
        id: "suggestions-off",
        name: "Turn off Start suggestions",
        description: "Stops Windows suggesting apps in the Start menu. Tidier, with no real speed change.",
        requires_admin: false,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec { hive: Hive::Hkcu, path: r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager", name: "SystemPaneSuggestionsEnabled", target: 0 }],
    },
    TweakDef {
        id: "gpu-sched",
        name: "Hardware-accelerated GPU scheduling",
        description: "Lets the graphics card manage its own work queue, which can reduce input latency. Takes effect after a restart. Works only if your graphics driver supports it.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers",
            name: "HwSchMode",
            target: 2,
        }],
    },
    TweakDef {
        id: "nagle",
        name: "Disable Nagle's algorithm",
        description: "Sends small network packets straight away instead of waiting to batch them, which can lower ping in some games. It only affects TCP traffic, so most modern shooters that use UDP will not change, and many TCP games already turn Nagle off themselves. May slightly increase network traffic. Applies to each active network adapter.",
        requires_admin: true,
        needs_restart: false,
        per_interface: true,
        values: &[
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{guid}",
                name: "TcpAckFrequency",
                target: 1,
            },
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{guid}",
                name: "TCPNoDelay",
                target: 1,
            },
        ],
    },
    TweakDef {
        id: "game-mode",
        name: "Windows Game Mode",
        description: "Lets Windows give your game more processor time while it runs. Turns on the built-in Game Mode setting for your user account. No administrator rights needed.",
        requires_admin: false,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hkcu,
            path: r"Software\Microsoft\GameBar",
            name: "AutoGameModeEnabled",
            target: 1,
        }],
    },
    TweakDef {
        id: "game-dvr",
        name: "Turn off Game DVR background recording",
        description: "Stops Windows recording gameplay in the background for your account. Some people see less background load while gaming. No measured gain has been confirmed. No administrator rights needed.",
        requires_admin: false,
        needs_restart: false,
        per_interface: false,
        values: &[
            ValueSpec {
                hive: Hive::Hkcu,
                path: r"System\GameConfigStore",
                name: "GameDVR_Enabled",
                target: 0,
            },
            ValueSpec {
                hive: Hive::Hkcu,
                path: r"Software\Microsoft\Windows\CurrentVersion\GameDVR",
                name: "AppCaptureEnabled",
                target: 0,
            },
        ],
    },
    TweakDef {
        id: "fso",
        name: "Turn off fullscreen optimizations",
        description: "Makes fullscreen games use classic exclusive fullscreen instead of Windows' fullscreen optimisation. Can reduce latency in some older games, but may change behaviour in others, such as Alt-Tab. Test each game you play. No administrator rights needed.",
        requires_admin: false,
        needs_restart: false,
        per_interface: false,
        values: &[
            ValueSpec {
                hive: Hive::Hkcu,
                path: r"System\GameConfigStore",
                name: "GameDVR_FSEBehaviorMode",
                target: 2,
            },
            ValueSpec {
                hive: Hive::Hkcu,
                path: r"System\GameConfigStore",
                name: "GameDVR_HonorUserFSEBehaviorMode",
                target: 1,
            },
        ],
    },
    TweakDef {
        id: "power-throttling",
        name: "Turn off power throttling",
        description: "Stops Windows slowing background parts of a program to save power. Can help steady frame timing on a desktop. Uses more power on laptops, so battery life will drop. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SYSTEM\CurrentControlSet\Control\Power\PowerThrottling",
            name: "PowerThrottlingOff",
            target: 1,
        }],
    },
    TweakDef {
        id: "system-responsiveness",
        name: "Give games more CPU share (MMCSS)",
        description: "Windows reserves 20% of CPU time for low-priority background tasks while games and media run. This lowers the reserve to 10%, the lowest value Windows accepts (anything under 10 is treated as 20). Gain is small and unmeasured. Needs administrator rights and a restart.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
            name: "SystemResponsiveness",
            target: 10,
        }],
    },
    TweakDef {
        id: "games-task-priority",
        name: "Raise the Games scheduling priority",
        description: "Raises the priority Windows' multimedia scheduler gives threads that register as games, from 2 to 6 (range 1 to 8). Only affects games that use this scheduler. Gain is unmeasured. Needs administrator rights and a restart.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
            name: "Priority",
            target: 6,
        }],
    },
    TweakDef {
        id: "game-recording-policy",
        name: "Turn off Windows game recording for all users",
        description: "Sets the Windows policy that disallows game recording and broadcasting on this PC, so the recording service has nothing to run. Microsoft documents it as enforced on Windows 10 desktop only, so on Windows 11 it may do nothing. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Windows\GameDVR",
            name: "AllowGameDVR",
            target: 0,
        }],
    },
    TweakDef {
        id: "controller-game-bar",
        name: "Stop the controller button opening Game Bar",
        description: "Stops the Xbox button on a controller from popping the Game Bar overlay over your game. Does not remove Game Bar. No administrator rights needed.",
        requires_admin: false,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hkcu,
            path: r"Software\Microsoft\GameBar",
            name: "UseNexusForGameBarEnabled",
            target: 0,
        }],
    },
    TweakDef {
        id: "delivery-optimization",
        name: "Stop sharing Windows updates with other PCs",
        description: "Sets Delivery Optimization to download from Microsoft only, so your PC no longer uploads update files to other PCs, which can use upload bandwidth while you play. Windows Update itself keeps working. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
            name: "DODownloadMode",
            target: 0,
        }],
    },
    TweakDef {
        id: "background-apps",
        name: "Stop Store apps running in the background",
        description: "Sets the Windows policy that stops Microsoft Store apps working in the background, freeing a little CPU and memory. Side effect: mail, messaging and similar apps will not update or notify until you open them. Does not affect normal programs or Windows security. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Windows\AppPrivacy",
            name: "LetAppsRunInBackground",
            target: 2,
        }],
    },
    TweakDef {
        id: "network-throttling",
        name: "Remove the multimedia network throttle",
        description: "While media or games run, Windows' multimedia scheduler limits network packet processing to 10 packets per millisecond. This switches that limit off. Reports of lower ping are mixed, and a few people see higher audio or DPC latency instead, so check how your PC behaves and turn it off again if it gets worse. Needs administrator rights and a restart.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile",
            name: "NetworkThrottlingIndex",
            target: 0xFFFF_FFFF,
        }],
    },
    TweakDef {
        id: "update-bandwidth-limit",
        name: "Cap Windows Update downloads at 20% of your bandwidth",
        description: "Stops Windows Update from filling your connection while you play, which is a common cause of ping spikes. Updates download more slowly in return. Windows Update itself keeps working. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
                name: "DOPercentageMaxBackgroundBandwidth",
                target: 20,
            },
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization",
                name: "DOPercentageMaxForegroundBandwidth",
                target: 20,
            },
        ],
    },
    TweakDef {
        id: "qos-reserve",
        name: "Set the QoS bandwidth reserve to 0%",
        description: "Windows only holds back bandwidth when a program asks for it, so on most PCs this changes nothing you can measure. It is harmless, and the policy is documented by Microsoft. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Windows\Psched",
            name: "NonBestEffortLimit",
            target: 0,
        }],
    },
    TweakDef {
        id: "mpo-off",
        name: "Turn off Multiplane Overlay (MPO)",
        description: "Fixes stutter, flicker and black flashes that some NVIDIA and AMD graphics setups get with multiple monitors or borderless windowed games. It is a fix for those problems, not a frame rate boost, so leave it off if you do not have them. Needs administrator rights and a restart.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Microsoft\Windows\Dwm",
            name: "OverlayTestMode",
            target: 5,
        }],
    },
    TweakDef {
        id: "memory-integrity-off",
        name: "Turn off Memory integrity (security trade-off)",
        description: "Memory integrity runs a security check on every driver using virtualization. Turning it off can raise frame rates in games that are limited by the processor, mostly on older CPUs. It also removes protection against malicious drivers, so only use it on a PC you keep clean. Windows may turn it back on if your organisation manages it. Needs administrator rights and a restart.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity",
            name: "Enabled",
            target: 0,
        }],
    },
    TweakDef {
        id: "global-timer-resolution",
        name: "Restore system-wide timer resolution",
        description: "Since Windows 10 version 2004, one program asking for a finer timer no longer speeds up the whole system. This restores the old behaviour, which only helps if a game or tool requests a fine timer, and it uses slightly more power. Windows 11 and Server 2022 or newer only; older versions ignore it. Needs administrator rights and a restart.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SYSTEM\CurrentControlSet\Control\Session Manager\kernel",
            name: "GlobalTimerResolutionRequests",
            target: 1,
        }],
    },
    TweakDef {
        id: "startup-delay",
        name: "Remove the startup app delay",
        description: "Windows waits about ten seconds after you sign in before it launches your startup apps. This removes that wait, so they start sooner. Your desktop may be busier for the first minute. Takes effect the next time you sign in. No administrator rights needed.",
        requires_admin: false,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hkcu,
            path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize",
            name: "StartupDelayInMSec",
            target: 0,
        }],
    },
    TweakDef {
        id: "transparency-off",
        name: "Turn off transparency effects",
        description: "Removes the see-through blur from the taskbar, Start menu and windows. Saves a little graphics work on weak or older graphics. No effect on fullscreen games. No administrator rights needed.",
        requires_admin: false,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hkcu,
            path: r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            name: "EnableTransparency",
            target: 0,
        }],
    },
    TweakDef {
        id: "widgets-off",
        name: "Turn off Windows 11 Widgets",
        description: "Sets the Windows policy that disables the Widgets panel and stops its background processes, which frees a little memory. Windows 11 only. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Dsh",
            name: "AllowNewsAndInterests",
            target: 0,
        }],
    },
    TweakDef {
        id: "tcp-ack-delay",
        name: "Shorten the delayed-ACK timer to zero",
        description: "Windows waits up to 200 ms before acknowledging some TCP packets. SpeedGuide's TCP Optimizer sets this timer to 0 for gaming. It works together with Disable Nagle's algorithm and only affects TCP traffic, so UDP games will not change. May slightly increase network traffic. Applies to each active network adapter. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: true,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{guid}",
            name: "TcpDelAckTicks",
            target: 0,
        }],
    },
    TweakDef {
        id: "games-gpu-priority",
        name: "Set the Games GPU priority to 8",
        description: "Sets the GPU priority Windows' multimedia scheduler gives games to 8, its highest useful value. Most Windows 10 and 11 installs already use 8, so this may show as already on and change nothing. Only affects games that use this scheduler. Needs administrator rights and a restart.",
        requires_admin: true,
        needs_restart: true,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile\Tasks\Games",
            name: "GPU Priority",
            target: 8,
        }],
    },
    TweakDef {
        id: "consumer-features-off",
        name: "Stop Windows installing suggested apps",
        description: "Sets the Windows policy that stops Windows quietly downloading and installing promoted apps and games in the background, which uses bandwidth, disk and memory. Apps you already have are not removed. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Windows\CloudContent",
            name: "DisableWindowsConsumerFeatures",
            target: 1,
        }],
    },
    TweakDef {
        id: "activity-history-off",
        name: "Turn off Activity History",
        description: "Stops Windows recording and uploading your app and file activity for the Timeline feature, which removes a small amount of background disk and network work. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SOFTWARE\Policies\Microsoft\Windows\System",
                name: "EnableActivityFeed",
                target: 0,
            },
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SOFTWARE\Policies\Microsoft\Windows\System",
                name: "PublishUserActivities",
                target: 0,
            },
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SOFTWARE\Policies\Microsoft\Windows\System",
                name: "UploadUserActivities",
                target: 0,
            },
        ],
    },
    TweakDef {
        id: "no-forced-restart",
        name: "Stop Windows restarting for updates while you are signed in",
        description: "Sets the Windows policy that prevents an automatic restart for updates while someone is signed in, so an update cannot close your game mid-match. Updates still install, and you need to restart yourself to finish them. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Windows\WindowsUpdate\AU",
            name: "NoAutoRebootWithLoggedOnUsers",
            target: 1,
        }],
    },
    TweakDef {
        id: "telemetry-minimum",
        name: "Reduce diagnostic data and feedback prompts",
        description: "Sets the Windows policy for the lowest diagnostic data level and stops feedback pop-ups. Windows Home and Pro treat the lowest setting as Required rather than fully off, so this trims background reporting but does not remove it. No measurable ping or FPS gain is expected. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
                name: "AllowTelemetry",
                target: 0,
            },
            ValueSpec {
                hive: Hive::Hklm,
                path: r"SOFTWARE\Policies\Microsoft\Windows\DataCollection",
                name: "DoNotShowFeedbackNotifications",
                target: 1,
            },
        ],
    },
    TweakDef {
        id: "advertising-id-off",
        name: "Turn off the advertising ID for all users",
        description: "Sets the Windows policy that stops apps using your advertising ID. A privacy setting with no effect on ping or FPS. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Policies\Microsoft\Windows\AdvertisingInfo",
            name: "DisabledByGroupPolicy",
            target: 1,
        }],
    },
    TweakDef {
        id: "error-reporting-off",
        name: "Turn off Windows Error Reporting",
        description: "Stops Windows collecting and sending crash reports, which avoids a short burst of disk and network work after a program crashes. You will no longer be offered Microsoft's crash fixes. Needs administrator rights.",
        requires_admin: true,
        needs_restart: false,
        per_interface: false,
        values: &[ValueSpec {
            hive: Hive::Hklm,
            path: r"SOFTWARE\Microsoft\Windows\Windows Error Reporting",
            name: "Disabled",
            target: 1,
        }],
    },
];

pub fn find(id: &str) -> Option<&'static TweakDef> {
    CATALOG.iter().find(|t| t.id == id)
}

/// A concrete value to write, after `{guid}` substitution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegValue {
    pub hive: Hive,
    pub path: String,
    pub name: String,
    pub target: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegError {
    AccessDenied,
    Other(String),
}

/// The only way this crate touches the registry.
pub trait Registry {
    fn read_dword(&self, hive: Hive, path: &str, name: &str) -> Result<Option<u32>, RegError>;
    fn write_dword(&mut self, hive: Hive, path: &str, name: &str, value: u32) -> Result<(), RegError>;
    fn delete_value(&mut self, hive: Hive, path: &str, name: &str) -> Result<(), RegError>;
}

/// One value as it was before a tweak changed it. `previous: None` means the value did not exist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Saved {
    pub value: RegValue,
    pub previous: Option<u32>,
}

/// The restore record, keyed by tweak id.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backup {
    pub tweaks: BTreeMap<String, Vec<Saved>>,
}

impl Backup {
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("The restore record is damaged: {e}"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    NotApplied,
    Applied,
    Partial,
}

/// Turns a tweak definition into concrete registry values for this machine.
pub fn resolve(def: &TweakDef, interfaces: &[String]) -> Result<Vec<RegValue>, String> {
    if !def.per_interface {
        return Ok(def.values.iter().map(|v| to_reg(v, v.path)).collect());
    }
    if interfaces.is_empty() {
        return Err("No active network adapter was found.".into());
    }
    let mut out = Vec::new();
    for guid in interfaces {
        for v in def.values {
            out.push(to_reg(v, &v.path.replace("{guid}", guid)));
        }
    }
    Ok(out)
}

fn to_reg(v: &ValueSpec, path: &str) -> RegValue {
    RegValue {
        hive: v.hive,
        path: path.to_string(),
        name: v.name.to_string(),
        target: v.target,
    }
}

fn explain(e: RegError) -> String {
    match e {
        RegError::AccessDenied => ADMIN_MESSAGE.to_string(),
        RegError::Other(s) => s,
    }
}

fn same_key(a: &RegValue, b: &RegValue) -> bool {
    a.hive == b.hive && a.path == b.path && a.name == b.name
}

/// Whether the current registry values match the tweak's targets.
pub fn status(reg: &dyn Registry, values: &[RegValue]) -> Result<State, String> {
    if values.is_empty() {
        return Ok(State::NotApplied);
    }
    let mut matching = 0usize;
    for v in values {
        let current = reg.read_dword(v.hive, &v.path, &v.name).map_err(explain)?;
        if current == Some(v.target) {
            matching += 1;
        }
    }
    Ok(if matching == 0 {
        State::NotApplied
    } else if matching == values.len() {
        State::Applied
    } else {
        State::Partial
    })
}

/// The value saved for this key on an earlier apply, if any.
fn remembered(backup: &Backup, id: &str, v: &RegValue) -> Option<Option<u32>> {
    backup
        .tweaks
        .get(id)?
        .iter()
        .find(|s| same_key(&s.value, v))
        .map(|s| s.previous)
}

fn restore(reg: &mut dyn Registry, s: &Saved) -> Result<(), RegError> {
    let v = &s.value;
    match s.previous {
        Some(x) => reg.write_dword(v.hive, &v.path, &v.name, x),
        None => reg.delete_value(v.hive, &v.path, &v.name),
    }
}

fn rollback(reg: &mut dyn Registry, done: &[Saved]) {
    for s in done.iter().rev() {
        let _ = restore(reg, s);
    }
}

/// Applies a tweak. Records each value's previous state first. If any write fails,
/// the writes already made in this call are undone and the error is returned.
pub fn apply(
    reg: &mut dyn Registry,
    def: &TweakDef,
    interfaces: &[String],
    backup: &mut Backup,
) -> Result<(), String> {
    let values = resolve(def, interfaces)?;
    let mut done: Vec<Saved> = Vec::new();

    for v in values {
        // Re-applying must keep the original value on record, not the value we set last time.
        let previous = match remembered(backup, def.id, &v) {
            Some(p) => p,
            None => match reg.read_dword(v.hive, &v.path, &v.name) {
                Ok(p) => p,
                Err(e) => {
                    rollback(reg, &done);
                    return Err(explain(e));
                }
            },
        };
        if let Err(e) = reg.write_dword(v.hive, &v.path, &v.name, v.target) {
            rollback(reg, &done);
            return Err(explain(e));
        }
        done.push(Saved { value: v, previous });
    }

    let entry = backup.tweaks.entry(def.id.to_string()).or_default();
    for s in done {
        if !entry.iter().any(|e| same_key(&e.value, &s.value)) {
            entry.push(s);
        }
    }
    Ok(())
}

/// Restores every value recorded for a tweak. Values that fail to restore stay on record,
/// so a later attempt can try again.
pub fn revert(reg: &mut dyn Registry, id: &str, backup: &mut Backup) -> Result<(), String> {
    let saved = match backup.tweaks.get(id) {
        Some(s) if !s.is_empty() => s.clone(),
        _ => return Ok(()),
    };
    let mut left = Vec::new();
    let mut errors = Vec::new();
    for s in saved {
        if let Err(e) = restore(reg, &s) {
            errors.push(explain(e));
            left.push(s);
        }
    }
    if left.is_empty() {
        backup.tweaks.remove(id);
    } else {
        backup.tweaks.insert(id.to_string(), left);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct Fake {
        vals: HashMap<(Hive, String, String), u32>,
        deny_writes_to: Option<String>,
    }

    impl Registry for Fake {
        fn read_dword(&self, hive: Hive, path: &str, name: &str) -> Result<Option<u32>, RegError> {
            Ok(self.vals.get(&(hive, path.into(), name.into())).copied())
        }
        fn write_dword(&mut self, hive: Hive, path: &str, name: &str, value: u32) -> Result<(), RegError> {
            if self.deny_writes_to.as_deref() == Some(name) {
                return Err(RegError::AccessDenied);
            }
            self.vals.insert((hive, path.into(), name.into()), value);
            Ok(())
        }
        fn delete_value(&mut self, hive: Hive, path: &str, name: &str) -> Result<(), RegError> {
            self.vals.remove(&(hive, path.into(), name.into()));
            Ok(())
        }
    }

    fn def(id: &str) -> &'static TweakDef {
        find(id).expect("tweak exists")
    }

    fn gpu_value(reg: &Fake) -> Option<u32> {
        reg.vals.get(&(Hive::Hklm, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers".into(), "HwSchMode".into())).copied()
    }

    #[test]
    fn catalog_is_consistent() {
        let mut ids = std::collections::HashSet::new();
        for t in CATALOG {
            assert!(ids.insert(t.id), "duplicate id {}", t.id);
            for v in t.values {
                assert_eq!(v.path.contains("{guid}"), t.per_interface, "{} placeholder mismatch", t.id);
            }
        }
    }

    #[test]
    fn apply_then_revert_restores_original() {
        let mut reg = Fake::default();
        reg.vals.insert((Hive::Hklm, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers".into(), "HwSchMode".into()), 1);
        let mut backup = Backup::default();
        apply(&mut reg, def("gpu-sched"), &[], &mut backup).unwrap();
        assert_eq!(gpu_value(&reg), Some(2));
        revert(&mut reg, "gpu-sched", &mut backup).unwrap();
        assert_eq!(gpu_value(&reg), Some(1));
        assert!(backup.tweaks.is_empty());
    }

    #[test]
    fn revert_removes_value_that_was_not_there() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        apply(&mut reg, def("gpu-sched"), &[], &mut backup).unwrap();
        assert_eq!(gpu_value(&reg), Some(2));
        revert(&mut reg, "gpu-sched", &mut backup).unwrap();
        assert_eq!(gpu_value(&reg), None);
    }

    #[test]
    fn reapply_keeps_the_original_value_on_record() {
        let mut reg = Fake::default();
        reg.vals.insert((Hive::Hklm, r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers".into(), "HwSchMode".into()), 1);
        let mut backup = Backup::default();
        apply(&mut reg, def("gpu-sched"), &[], &mut backup).unwrap();
        apply(&mut reg, def("gpu-sched"), &[], &mut backup).unwrap();
        assert_eq!(backup.tweaks["gpu-sched"][0].previous, Some(1));
        revert(&mut reg, "gpu-sched", &mut backup).unwrap();
        assert_eq!(gpu_value(&reg), Some(1));
    }

    #[test]
    fn status_tracks_applied_and_partial() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        let ifaces = vec!["{A}".to_string(), "{B}".to_string()];
        let values = resolve(def("nagle"), &ifaces).unwrap();
        assert_eq!(status(&reg, &values).unwrap(), State::NotApplied);
        apply(&mut reg, def("nagle"), &ifaces, &mut backup).unwrap();
        assert_eq!(status(&reg, &values).unwrap(), State::Applied);
        reg.vals.insert((Hive::Hklm, r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\{B}".into(), "TCPNoDelay".into()), 0);
        assert_eq!(status(&reg, &values).unwrap(), State::Partial);
    }

    #[test]
    fn nagle_without_an_adapter_is_an_error() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        assert!(apply(&mut reg, def("nagle"), &[], &mut backup).is_err());
        assert!(reg.vals.is_empty());
    }

    #[test]
    fn failed_write_rolls_back_earlier_writes() {
        let mut reg = Fake { deny_writes_to: Some("TCPNoDelay".into()), ..Default::default() };
        let mut backup = Backup::default();
        let err = apply(&mut reg, def("nagle"), &["{A}".to_string()], &mut backup).unwrap_err();
        assert!(err.contains("Administrator"));
        assert!(reg.vals.is_empty(), "TcpAckFrequency should have been rolled back");
        assert!(backup.tweaks.is_empty());
    }

    #[test]
    fn backup_round_trips_through_json() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        apply(&mut reg, def("game-mode"), &[], &mut backup).unwrap();
        let text = backup.to_json().unwrap();
        assert_eq!(Backup::from_json(&text).unwrap(), backup);
        assert!(Backup::from_json("not json").is_err());
    }

    #[test]
    fn machine_wide_tweaks_require_administrator() {
        for t in CATALOG {
            let touches_hklm = t.values.iter().any(|v| v.hive == Hive::Hklm);
            assert_eq!(t.requires_admin, touches_hklm, "{} admin flag does not match its registry hive", t.id);
        }
    }

    #[test]
    fn every_tweak_has_a_description_and_values() {
        for t in CATALOG {
            assert!(!t.name.is_empty() && !t.description.is_empty(), "{} needs text", t.id);
            assert!(!t.values.is_empty(), "{} has no values", t.id);
        }
    }

    #[test]
    fn network_throttle_uses_the_off_value_and_reverts() {
        let path = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Multimedia\SystemProfile";
        let mut reg = Fake::default();
        reg.vals.insert((Hive::Hklm, path.into(), "NetworkThrottlingIndex".into()), 10);
        let mut backup = Backup::default();
        apply(&mut reg, def("network-throttling"), &[], &mut backup).unwrap();
        assert_eq!(reg.vals[&(Hive::Hklm, path.into(), "NetworkThrottlingIndex".into())], 0xFFFF_FFFF);
        revert(&mut reg, "network-throttling", &mut backup).unwrap();
        assert_eq!(reg.vals[&(Hive::Hklm, path.into(), "NetworkThrottlingIndex".into())], 10);
    }

    #[test]
    fn update_bandwidth_limit_sets_both_values_and_reverts_cleanly() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        apply(&mut reg, def("update-bandwidth-limit"), &[], &mut backup).unwrap();
        assert_eq!(reg.vals.len(), 2);
        revert(&mut reg, "update-bandwidth-limit", &mut backup).unwrap();
        assert!(reg.vals.is_empty());
    }

    #[test]
    fn delayed_ack_timer_applies_to_every_adapter_and_reverts() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        let ifaces = vec!["{A}".to_string(), "{B}".to_string()];
        apply(&mut reg, def("tcp-ack-delay"), &ifaces, &mut backup).unwrap();
        assert_eq!(reg.vals.len(), 2);
        assert!(reg.vals.values().all(|v| *v == 0));
        revert(&mut reg, "tcp-ack-delay", &mut backup).unwrap();
        assert!(reg.vals.is_empty());
    }

    #[test]
    fn activity_history_sets_all_three_values_and_reports_partial() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        let values = resolve(def("activity-history-off"), &[]).unwrap();
        assert_eq!(values.len(), 3);
        apply(&mut reg, def("activity-history-off"), &[], &mut backup).unwrap();
        assert_eq!(status(&reg, &values).unwrap(), State::Applied);
        reg.vals.insert((Hive::Hklm, r"SOFTWARE\Policies\Microsoft\Windows\System".into(), "UploadUserActivities".into()), 1);
        assert_eq!(status(&reg, &values).unwrap(), State::Partial);
    }

    #[test]
    fn revert_without_a_record_does_nothing() {
        let mut reg = Fake::default();
        let mut backup = Backup::default();
        assert!(revert(&mut reg, "gpu-sched", &mut backup).is_ok());
        assert!(reg.vals.is_empty());
    }
}
