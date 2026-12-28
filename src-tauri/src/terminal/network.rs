//! Network and ping pack
use super::{action, registry, Tweak};

/// Changes one driver setting on every connected physical adapter.
fn adapter(id: &'static str, name: &'static str, info: &'static str, keyword: &str) -> Tweak {
    let find = format!("$props=@(Get-NetAdapter -Physical | Where-Object Status -eq 'Up' |
  Get-NetAdapterAdvancedProperty -RegistryKeyword '{keyword}' -ErrorAction SilentlyContinue)
if(-not $props){{ throw 'Your adapter does not support this setting' }}
");
    Tweak {
        pack: "", id, name, info, admin: true, restart: false,
        backup: format!("{find}ConvertTo-Json -Compress -InputObject @($props | ForEach-Object {{ @{{n=$_.Name;v=\"$($_.RegistryValue[0])\"}} }})"),
        apply: format!("{find}foreach($p in $props){{ Set-NetAdapterAdvancedProperty -Name $p.Name -RegistryKeyword '{keyword}' -RegistryValue 0 }}"),
        revert: format!("$old=$env:FIXOVSKY_BACKUP | ConvertFrom-Json
foreach($o in $old){{ Set-NetAdapterAdvancedProperty -Name $o.n -RegistryKeyword '{keyword}' -RegistryValue $o.v }}"),
    }
}

fn cloudflare_dns() -> Tweak {
    const UP: &str = "Get-NetAdapter -Physical | Where-Object Status -eq 'Up'";
    Tweak {
        pack: "", id: "dns", name: "Use Cloudflare DNS",
        info: "Changes name lookups only, not in-game ping. Skip on work or school networks.",
        admin: true, restart: false,
        backup: format!("ConvertTo-Json -Compress -InputObject @({UP} | ForEach-Object {{
  $k=\"HKLM:\\SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces\\$($_.InterfaceGuid)\"
  @{{i=$_.ifIndex;s=\"$((Get-ItemProperty -LiteralPath $k).NameServer)\"}} }})"),
        apply: format!("{UP} | ForEach-Object {{ Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex -ServerAddresses '1.1.1.1','1.0.0.1' }}"),
        revert: "$old=$env:FIXOVSKY_BACKUP | ConvertFrom-Json
foreach($a in $old){
  if($a.s){ Set-DnsClientServerAddress -InterfaceIndex $a.i -ServerAddresses ($a.s -split '[, ]+') }
  else { Run netsh interface ipv4 set dnsservers \"name=$($a.i)\" source=dhcp }
}".into(),
    }
}

pub fn tweaks() -> Vec<Tweak> {
    vec![
        action("ping-test", "Test ping and jitter", "Run before and after other network tweaks.",
            "$r=@(Test-Connection 1.1.1.1 -Count 10)
$m=$r | Measure-Object ResponseTime -Average -Minimum -Maximum
\"Replies $($r.Count)/10  min $($m.Minimum) ms  avg $([math]::Round($m.Average,1)) ms  max $($m.Maximum) ms\""),
        adapter("ethernet-eee", "Turn off Energy Efficient Ethernet",
            "Can help with latency spikes. Briefly drops the connection.", "*EEE"),
        adapter("interrupt-moderation", "Turn off interrupt moderation",
            "Slightly lower latency for more CPU use. Briefly drops the connection.", "*InterruptModeration"),
        adapter("flow-control", "Turn off flow control",
            "Effect depends on your router. Briefly drops the connection.", "*FlowControl"),
        registry("update-sharing", "Stop sharing updates with other PCs",
            "Stops Windows Update uploading in the background.", true, false, "",
            &[("HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\DeliveryOptimization", "'DODownloadMode'", "DWord", "0")]),
        registry("net-throttling", "Turn off multimedia network throttling",
            "Only matters when audio or video plays during heavy traffic.", true, true, "",
            &[("HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "'NetworkThrottlingIndex'", "DWord", "-1")]),
        cloudflare_dns(),
        action("flush-dns", "Flush DNS cache", "Fixes stale lookups. It does not lower ping.",
            "Run ipconfig /flushdns"),
    ]
}
