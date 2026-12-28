//! Fixovsky Tweaks native backend.
//!
//! Rules for every command added here:
//! 1. Real data only. If a reading or action is not implemented, return an
//!    error. Never return simulated hardware values.
//! 2. Every change records the previous value first, so it can be undone.
//! 3. Nothing is changed without the user pressing a switch.

mod fortnite;
mod restore;
mod safety;
mod terminal;
mod tweaks;

use serde::Serialize;
use tauri::Manager;

#[derive(Serialize)]
struct AppInfo {
    name: &'static str,
    version: &'static str,
    os: &'static str,
    /// True once the real Windows monitoring backend is wired up.
    backend_ready: bool,
}

#[tauri::command]
fn app_info() -> AppInfo {
    AppInfo {
        name: "Fixovsky Tweaks",
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        backend_ready: true,
    }
}

struct Monitor(std::sync::Mutex<(sysinfo::System, sysinfo::Networks, std::time::Instant)>);

#[derive(Serialize)]
struct Disk { name: String, used_percent: f64 }

#[derive(Serialize)]
struct Snapshot { cpu: f32, ram: f64, processes: usize, down: f64, up: f64, disks: Vec<Disk> }

/// Real readings from this PC. Network rates are megabits per second since the last call.
#[tauri::command]
fn system_snapshot(state: tauri::State<'_, Monitor>) -> Result<Snapshot, String> {
    let mut guard = state.0.lock().map_err(|_| "Monitor unavailable".to_string())?;
    let (sys, net, last) = &mut *guard;
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    net.refresh(true);
    let secs = last.elapsed().as_secs_f64().max(0.1);
    *last = std::time::Instant::now();
    let (rx, tx) = net.iter().fold((0u64, 0u64), |(r, t), (_, n)| (r + n.received(), t + n.transmitted()));
    let disks = sysinfo::Disks::new_with_refreshed_list()
        .iter()
        .filter(|d| d.total_space() > 0)
        .map(|d| Disk {
            name: d.mount_point().to_string_lossy().into_owned(),
            used_percent: (d.total_space() - d.available_space()) as f64 / d.total_space() as f64 * 100.0,
        })
        .collect();
    Ok(Snapshot {
        cpu: sys.global_cpu_usage(),
        ram: sys.used_memory() as f64 / sys.total_memory().max(1) as f64 * 100.0,
        processes: sys.processes().len(),
        down: rx as f64 * 8.0 / 1e6 / secs,
        up: tx as f64 * 8.0 / 1e6 / secs,
        disks,
    })
}

#[tauri::command]
async fn run_terminal(app: tauri::AppHandle, id: String, revert: bool) -> Result<String, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("backups");
    tauri::async_runtime::spawn_blocking(move || terminal::run(&id, revert, &dir))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn list_terminal() -> Vec<serde_json::Value> {
    terminal::catalog().iter().map(|t| serde_json::json!({
        "pack": t.pack, "id": t.id, "name": t.name, "info": t.info,
        "admin": t.admin, "restart": t.restart, "command": t.apply
    })).collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Monitor(std::sync::Mutex::new((
            sysinfo::System::new(),
            sysinfo::Networks::new_with_refreshed_list(),
            std::time::Instant::now(),
        ))))
        .invoke_handler(tauri::generate_handler![
            app_info,
            safety::system_info,
            list_terminal,
            run_terminal,
            fortnite::apply_fortnite,
            fortnite::restore_fortnite,
            system_snapshot,
            tweaks::list_tweaks,
            tweaks::apply_tweak,
            tweaks::revert_tweak,
            restore::open_restore_point_dialog
        ])
        .run(tauri::generate_context!())
        .expect("error while running Fixovsky Tweaks");
}
