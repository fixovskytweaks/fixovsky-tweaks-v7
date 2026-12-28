//! FPS pack
use super::{registry, Tweak};

const PLAN: &str = "7f0c2b1e-5a3d-4c8e-9b21-6d4f8a1c3e55";

fn power_plan() -> Tweak {
    Tweak {
        pack: "",
        id: "power-plan",
        name: "Fixovsky power plan",
        info: "Copies your current plan, then disables USB selective suspend and PCIe power saving when plugged in. Uses more power.",
        admin: true,
        restart: false,
        backup: "[regex]::Match((powercfg /getactivescheme),'[0-9a-fA-F-]{36}').Value".into(),
        apply: format!("$p='{PLAN}'
if(-not ((powercfg /list) -match $p)){{
  $cur=[regex]::Match((powercfg /getactivescheme),'[0-9a-fA-F-]{{36}}').Value
  Run powercfg /duplicatescheme $cur $p
}}
Run powercfg /changename $p 'Fixovsky Performance'
Run powercfg /setacvalueindex $p 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0
Run powercfg /setacvalueindex $p 501a4d13-42af-4429-9fd1-a8218c268e20 ee12f906-d277-404b-b6da-e5fa1a576df5 0
Run powercfg /setactive $p"),
        revert: format!("Run powercfg /setactive $env:FIXOVSKY_BACKUP.Trim()
Run powercfg /delete '{PLAN}'"),
    }
}

const FIND_FORTNITE: &str = "$dat=Get-Content \"$env:ProgramData\\Epic\\UnrealEngineLauncher\\LauncherInstalled.dat\" -Raw | ConvertFrom-Json
$dir=($dat.InstallationList | Where-Object AppName -eq 'Fortnite').InstallLocation
if(-not $dir){ throw 'Fortnite install not found' }
$exe=Join-Path $dir 'FortniteGame\\Binaries\\Win64\\FortniteClient-Win64-Shipping.exe'
";

pub fn tweaks() -> Vec<Tweak> {
    const DX: &str = "HKCU:\\Software\\Microsoft\\DirectX\\UserGpuPreferences";
    const LAYERS: &str = "HKCU:\\Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers";
    vec![
        power_plan(),
        registry("fortnite-gpu", "Fortnite on high-performance GPU",
            "Helps PCs with two GPUs, such as most gaming laptops.", false, false,
            FIND_FORTNITE, &[(DX, "$exe", "String", "'GpuPreference=2;'")]),
        registry("fullscreen-opt", "Disable fullscreen optimisations for Fortnite",
            "Results vary. Test before and after.", false, false,
            FIND_FORTNITE, &[(LAYERS, "$exe", "String", "'~ DISABLEDXMAXIMIZEDWINDOWEDMODE'")]),
        registry("game-dvr", "Turn off background recording",
            "Stops Xbox Game Bar capture. You lose its clips and recording.", false, false, "",
            &[("HKCU:\\System\\GameConfigStore", "'GameDVR_Enabled'", "DWord", "0"),
              ("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "'AppCaptureEnabled'", "DWord", "0")]),
        registry("game-mode", "Turn on Game Mode",
            "Windows prioritises the game. Often already on.", false, false, "",
            &[("HKCU:\\Software\\Microsoft\\GameBar", "'AutoGameModeEnabled'", "DWord", "1")]),
        registry("transparency", "Turn off transparency effects",
            "Small saving, mostly on weak GPUs.", false, false, "",
            &[("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "'EnableTransparency'", "DWord", "0")]),
        registry("animations", "Turn off window animations",
            "Snappier desktop. Little or no in-game FPS change.", false, true, "",
            &[("HKCU:\\Control Panel\\Desktop\\WindowMetrics", "'MinAnimate'", "String", "'0'"),
              ("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "'TaskbarAnimations'", "DWord", "0")]),
    ]
}
