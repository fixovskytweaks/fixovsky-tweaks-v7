//! Shared runner for the four packs. Scripts live in Rust: the UI only ever sends an id.
use std::{fs, path::Path, process::Command};

mod delay;
mod fps;
mod network;
mod privacy;

pub struct Tweak {
    pub pack: &'static str,
    pub id: &'static str,
    pub name: &'static str,
    pub info: &'static str,
    pub admin: bool,
    pub restart: bool,
    backup: String, // prints the current state
    pub apply: String,
    revert: String, // empty = one-off action
}

const HEADER: &str = "$ErrorActionPreference='Stop'\n\
function Run { & $args[0] $args[1..($args.Length-1)]; if($LASTEXITCODE){throw \"$($args[0]) failed ($LASTEXITCODE)\"} }\n";

/// (key, value name, type, new data). Names may be PowerShell expressions.
type Reg = (&'static str, &'static str, &'static str, &'static str);

fn registry(id: &'static str, name: &'static str, info: &'static str,
            admin: bool, restart: bool, setup: &str, values: &[Reg]) -> Tweak {
    let list: Vec<String> = values.iter()
        .map(|(k, n, t, d)| format!("@{{k='{k}';n={n};t='{t}';d={d}}}"))
        .collect();
    let list = format!("{setup}$set=@({})\n", list.join(","));
    Tweak {
        pack: "", id, name, info, admin, restart,
        backup: format!("{list}\
$old=foreach($v in $set){{
  $key=Get-Item -LiteralPath $v.k -ErrorAction SilentlyContinue
  $has=[bool]($key -and ($key.GetValueNames() -contains $v.n))
  @{{k=$v.k;n=$v.n;has=$has;
    t=$(if($has){{\"$($key.GetValueKind($v.n))\"}});
    d=$(if($has){{$key.GetValue($v.n)}})}}
}}
ConvertTo-Json -Compress -InputObject @($old)"),
        apply: format!("{list}\
foreach($v in $set){{
  if(-not (Test-Path -LiteralPath $v.k)){{ New-Item -Path $v.k -Force | Out-Null }}
  New-ItemProperty -LiteralPath $v.k -Name $v.n -PropertyType $v.t -Value $v.d -Force | Out-Null
}}"),
        revert: "$old=$env:FIXOVSKY_BACKUP | ConvertFrom-Json
foreach($v in $old){
  if($v.has){ New-ItemProperty -LiteralPath $v.k -Name $v.n -PropertyType $v.t -Value $v.d -Force | Out-Null }
  elseif(Test-Path -LiteralPath $v.k){ Remove-ItemProperty -LiteralPath $v.k -Name $v.n -ErrorAction SilentlyContinue }
}".into(),
    }
}

/// A one-off command with nothing to revert.
fn action(id: &'static str, name: &'static str, info: &'static str, script: &str) -> Tweak {
    Tweak { pack: "", id, name, info, admin: false, restart: false,
        backup: String::new(), apply: script.into(), revert: String::new() }
}

pub fn catalog() -> Vec<Tweak> {
    let packs = [("fps", fps::tweaks()), ("delay", delay::tweaks()),
                 ("network", network::tweaks()), ("privacy", privacy::tweaks())];
    packs.into_iter()
        .flat_map(|(pack, list)| list.into_iter().map(move |mut t| { t.pack = pack; t }))
        .collect()
}

fn powershell(script: &str, backup: &str) -> Result<String, String> {
    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &format!("{HEADER}{script}")])
        .env("FIXOVSKY_BACKUP", backup);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console popup
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
    if out.status.success() { Ok(text(&out.stdout)) } else { Err(text(&out.stderr)) }
}

/// Returns the terminal output to show in the UI.
pub fn run(id: &str, revert: bool, dir: &Path) -> Result<String, String> {
    let t = catalog().into_iter().find(|t| t.id == id).ok_or("Unknown tweak")?;
    if t.admin && powershell("Run net session | Out-Null", "").is_err() {
        return Err("Run Fixovsky as administrator for this tweak".into());
    }
    if !revert && !t.revert.is_empty() { crate::safety::require_restore_point()?; }
    let file = dir.join(format!("{id}.bak"));
    if revert {
        if t.revert.is_empty() { return Err("Nothing to revert".into()); }
        let old = fs::read_to_string(&file).map_err(|_| "This tweak was not applied by Fixovsky")?;
        let out = powershell(&t.revert, &old)?;
        fs::remove_file(file).map_err(|e| e.to_string())?;
        return Ok(out);
    }
    // Save the original state once, so applying twice never overwrites it.
    if !t.backup.is_empty() && !file.exists() {
        let old = powershell(&t.backup, "")?;
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        fs::write(&file, old).map_err(|e| e.to_string())?;
    }
    powershell(&t.apply, "")
}
