//! Opens Windows' own System Protection dialog, where the user creates a restore point.
//! The app does not press Create itself, so the user always sees and confirms it.

#[tauri::command]
pub fn open_restore_point_dialog() -> Result<(), String> {
    open_impl()
}

#[cfg(windows)]
fn open_impl() -> Result<(), String> {
    std::process::Command::new("SystemPropertiesProtection.exe")
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not open Windows System Protection: {e}"))
}

#[cfg(not(windows))]
fn open_impl() -> Result<(), String> {
    Err("Restore points only work on Windows.".into())
}
