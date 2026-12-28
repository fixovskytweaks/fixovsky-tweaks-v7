//! Real Windows tweaks, exposed to the interface as commands.
//! The rules live in the tweak-core crate. This file connects them to the
//! Windows registry and to the restore record saved on disk.

use serde::Serialize;
use tweak_core::{Backup, State};

const NOT_WINDOWS: &str = "Real tweaks only work on Windows.";

#[derive(Serialize)]
pub struct TweakView {
    pub id: String,
    pub name: String,
    pub description: String,
    pub requires_admin: bool,
    pub needs_restart: bool,
    pub state: State,
    pub error: Option<String>,
}

fn backup_path() -> Result<std::path::PathBuf, String> {
    let base = std::env::var("APPDATA").map_err(|_| "The AppData folder could not be found.".to_string())?;
    let dir = std::path::PathBuf::from(base).join("FixovskyTweaks");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Could not create the app folder: {e}"))?;
    Ok(dir.join("restore-record.json"))
}

fn load_backup() -> Result<Backup, String> {
    let path = backup_path()?;
    match std::fs::read_to_string(&path) {
        Ok(text) => Backup::from_json(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Backup::default()),
        Err(e) => Err(format!("Could not read the restore record: {e}")),
    }
}

/// Writes to a temporary file first, so a crash cannot leave a half-written record.
fn save_backup(backup: &Backup) -> Result<(), String> {
    let path = backup_path()?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, backup.to_json()?).map_err(|e| format!("Could not save the restore record: {e}"))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("Could not save the restore record: {e}"))
}

#[cfg(windows)]
mod windows_impl {
    use tweak_core::{Hive, RegError, Registry};
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
    use winreg::RegKey;

    pub struct WinRegistry;

    fn root(hive: Hive) -> RegKey {
        match hive {
            Hive::Hkcu => RegKey::predef(HKEY_CURRENT_USER),
            Hive::Hklm => RegKey::predef(HKEY_LOCAL_MACHINE),
        }
    }

    fn map(e: std::io::Error) -> RegError {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            RegError::AccessDenied
        } else {
            RegError::Other(e.to_string())
        }
    }

    impl Registry for WinRegistry {
        fn read_dword(&self, hive: Hive, path: &str, name: &str) -> Result<Option<u32>, RegError> {
            let key = match root(hive).open_subkey_with_flags(path, KEY_READ) {
                Ok(k) => k,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
                Err(e) => return Err(map(e)),
            };
            match key.get_value::<u32, _>(name) {
                Ok(v) => Ok(Some(v)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(map(e)),
            }
        }

        fn write_dword(&mut self, hive: Hive, path: &str, name: &str, value: u32) -> Result<(), RegError> {
            let (key, _) = root(hive)
                .create_subkey_with_flags(path, KEY_READ | KEY_WRITE)
                .map_err(map)?;
            key.set_value(name, &value).map_err(map)
        }

        fn delete_value(&mut self, hive: Hive, path: &str, name: &str) -> Result<(), RegError> {
            let key = match root(hive).open_subkey_with_flags(path, KEY_READ | KEY_WRITE) {
                Ok(k) => k,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
                Err(e) => return Err(map(e)),
            };
            match key.delete_value(name) {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(map(e)),
            }
        }
    }

    /// Adapters that currently have a real IP address, identified by their registry key name.
    pub fn active_interfaces() -> Vec<String> {
        let mut out = Vec::new();
        let base = match RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(
            r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces",
            KEY_READ,
        ) {
            Ok(k) => k,
            Err(_) => return out,
        };
        for name in base.enum_keys().filter_map(Result::ok) {
            let Ok(k) = base.open_subkey_with_flags(&name, KEY_READ) else {
                continue;
            };
            let ips = k.get_value::<Vec<String>, _>("IPAddress").unwrap_or_default();
            let dhcp = k.get_value::<String, _>("DhcpIPAddress").unwrap_or_default();
            let live = ips
                .iter()
                .chain(std::iter::once(&dhcp))
                .any(|a| !a.is_empty() && a != "0.0.0.0");
            if live {
                out.push(name);
            }
        }
        out
    }
}

#[cfg(windows)]
fn view(def: &tweak_core::TweakDef, reg: &windows_impl::WinRegistry) -> TweakView {
    let ifaces = if def.per_interface {
        windows_impl::active_interfaces()
    } else {
        Vec::new()
    };
    let (state, error) = match tweak_core::resolve(def, &ifaces).and_then(|vals| tweak_core::status(reg, &vals)) {
        Ok(s) => (s, None),
        Err(e) => (State::NotApplied, Some(e)),
    };
    TweakView {
        id: def.id.to_string(),
        name: def.name.to_string(),
        description: def.description.to_string(),
        requires_admin: def.requires_admin,
        needs_restart: def.needs_restart,
        state,
        error,
    }
}

#[cfg(windows)]
fn list_impl() -> Result<Vec<TweakView>, String> {
    let reg = windows_impl::WinRegistry;
    Ok(tweak_core::CATALOG.iter().map(|d| view(d, &reg)).collect())
}

#[cfg(windows)]
fn apply_impl(id: &str) -> Result<TweakView, String> {
    let def = tweak_core::find(id).ok_or("That tweak does not exist.")?;
    let mut backup = load_backup()?;
    let ifaces = if def.per_interface {
        windows_impl::active_interfaces()
    } else {
        Vec::new()
    };
    let mut reg = windows_impl::WinRegistry;
    tweak_core::apply(&mut reg, def, &ifaces, &mut backup)?;
    if let Err(e) = save_backup(&backup) {
        // Without a saved record the change cannot be undone later, so undo it now.
        let _ = tweak_core::revert(&mut reg, def.id, &mut backup);
        return Err(format!("The change was undone because its restore record could not be saved: {e}"));
    }
    Ok(view(def, &reg))
}

#[cfg(windows)]
fn revert_impl(id: &str) -> Result<TweakView, String> {
    let def = tweak_core::find(id).ok_or("That tweak does not exist.")?;
    let mut backup = load_backup()?;
    let mut reg = windows_impl::WinRegistry;
    tweak_core::revert(&mut reg, def.id, &mut backup)?;
    save_backup(&backup)?;
    Ok(view(def, &reg))
}

#[cfg(not(windows))]
fn list_impl() -> Result<Vec<TweakView>, String> {
    Err(NOT_WINDOWS.into())
}

#[cfg(not(windows))]
fn apply_impl(_id: &str) -> Result<TweakView, String> {
    Err(NOT_WINDOWS.into())
}

#[cfg(not(windows))]
fn revert_impl(_id: &str) -> Result<TweakView, String> {
    Err(NOT_WINDOWS.into())
}

#[tauri::command]
pub fn list_tweaks() -> Result<Vec<TweakView>, String> {
    list_impl()
}

#[tauri::command(async)]
pub fn apply_tweak(id: String) -> Result<TweakView, String> {
    crate::safety::require_restore_point()?;
    apply_impl(&id)
}

#[tauri::command]
pub fn revert_tweak(id: String) -> Result<TweakView, String> {
    revert_impl(&id)
}
