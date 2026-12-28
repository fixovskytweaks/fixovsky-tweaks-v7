//! Restore point check and hardware details. Read-only.
use std::process::Command;

fn ps(script: &str) -> Option<String> {
    let mut c = Command::new("powershell.exe");
    c.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    let o = c.output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).trim().to_string())
}

fn is_admin() -> bool {
    ps("([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators')").as_deref() == Some("True")
}

/// Every change calls this first. Windows only lists restore points to administrators.
pub fn require_restore_point() -> Result<(), String> {
    if !is_admin() { return Err("Run the app as administrator so it can check for a restore point.".into()); }
    let found = ps("$ErrorActionPreference='Stop'; @(Get-ComputerRestorePoint | Where-Object { [Management.ManagementDateTimeConverter]::ToDateTime($_.CreationTime) -gt (Get-Date).AddHours(-24) }).Count");
    match found.and_then(|n| n.parse::<u32>().ok()) {
        Some(n) if n > 0 => Ok(()),
        _ => Err("Create a restore point first. None from the last 24 hours was found.".into()),
    }
}

#[derive(serde::Serialize)]
pub struct Info { admin: bool, cpu: String, gpu: String, ram_gb: f64, restore_point: bool }

#[tauri::command(async)]
pub fn system_info() -> Info {
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    sys.refresh_cpu_all();
    Info {
        admin: is_admin(),
        cpu: sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default(),
        gpu: ps("(Get-CimInstance Win32_VideoController).Name -join ', '").unwrap_or_default(),
        ram_gb: sys.total_memory() as f64 / 1_073_741_824.0,
        restore_point: require_restore_point().is_ok(),
    }
}
