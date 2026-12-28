//! Changes a few graphics settings in Fortnite's own config file.
//! The first change saves a copy of the file, which Restore puts back.
use std::path::PathBuf;

const SETTINGS: [(&str, &str); 3] = [("sg.ShadowQuality", "0"), ("sg.EffectsQuality", "0"), ("sg.PostProcessQuality", "0")];

fn config() -> Result<PathBuf, String> {
    let base = std::env::var("LOCALAPPDATA").map_err(|_| "This only works on Windows.".to_string())?;
    let p = PathBuf::from(base).join(r"FortniteGame\Saved\Config\WindowsClient\GameUserSettings.ini");
    if p.is_file() { Ok(p) } else { Err("Fortnite settings not found. Start Fortnite once, close it, then try again.".into()) }
}

fn closed() -> Result<(), String> {
    let mut sys = sysinfo::System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let running = sys.processes().values().any(|p| p.name().to_string_lossy().starts_with("FortniteClient"));
    if running { Err("Close Fortnite first.".into()) } else { Ok(()) }
}

/// Replaces only keys that already exist, keeping every other line as it was.
fn edit(text: &str, fps: u32) -> (String, usize) {
    let fps = format!("{fps}.000000");
    let mut changed = 0;
    let out = text.split_inclusive('\n').map(|line| {
        let body = line.trim_end_matches(['\r', '\n']);
        let Some((key, _)) = body.split_once('=') else { return line.to_string() };
        let value = if key == "FrameRateLimit" { Some(fps.as_str()) } else { SETTINGS.iter().find(|s| s.0 == key).map(|s| s.1) };
        match value {
            Some(v) => { changed += 1; format!("{key}={v}{}", &line[body.len()..]) }
            None => line.to_string(),
        }
    }).collect();
    (out, changed)
}

#[tauri::command(async)]
pub fn apply_fortnite(fps: u32) -> Result<String, String> {
    if fps > 1000 { return Err("Choose 0 (no cap) up to 1000.".into()); }
    crate::safety::require_restore_point()?;
    closed()?;
    let path = config()?;
    let text = std::fs::read_to_string(&path).map_err(|e| format!("Could not read the settings file: {e}"))?;
    let (next, changed) = edit(&text, fps);
    if changed == 0 { return Err("None of the expected settings were found, so nothing was changed.".into()); }
    let backup = path.with_extension("fixovsky-backup");
    if !backup.exists() { std::fs::copy(&path, &backup).map_err(|e| format!("Could not back up the file, so nothing was changed: {e}"))?; }
    std::fs::write(&path, next).map_err(|e| format!("Could not save the settings: {e}"))?;
    Ok(format!("Updated {changed} settings."))
}

#[tauri::command]
pub fn restore_fortnite() -> Result<String, String> {
    closed()?;
    let path = config()?;
    let backup = path.with_extension("fixovsky-backup");
    if !backup.exists() { return Err("There is no backup to restore.".into()); }
    std::fs::copy(&backup, &path).map_err(|e| format!("Could not restore: {e}"))?;
    std::fs::remove_file(&backup).map_err(|e| format!("Restored, but the old backup could not be removed: {e}"))?;
    Ok("Your earlier settings are back.".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn edits_only_known_keys() {
        let (out, n) = super::edit("FrameRateLimit=0.000000\r\nsg.ShadowQuality=3\r\nName=x\r\n", 144);
        assert_eq!(out, "FrameRateLimit=144.000000\r\nsg.ShadowQuality=0\r\nName=x\r\n");
        assert_eq!(n, 2);
    }
}
