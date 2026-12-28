//! Input delay pack
use super::{registry, Tweak};

pub fn tweaks() -> Vec<Tweak> {
    const MOUSE: &str = "HKCU:\\Control Panel\\Mouse";
    const KEYS: &str = "HKCU:\\Control Panel\\Keyboard";
    vec![
        registry("mouse-accel", "Turn off mouse acceleration",
            "Consistent aim. Sign out and in to apply.", false, true, "",
            &[(MOUSE, "'MouseSpeed'", "String", "'0'"),
              (MOUSE, "'MouseThreshold1'", "String", "'0'"),
              (MOUSE, "'MouseThreshold2'", "String", "'0'")]),
        registry("key-repeat", "Fastest keyboard repeat",
            "Affects held keys in Windows and typing, not click-to-screen delay.", false, true, "",
            &[(KEYS, "'KeyboardDelay'", "String", "'0'"),
              (KEYS, "'KeyboardSpeed'", "String", "'31'")]),
        registry("sticky-keys", "Block accessibility key popups",
            "Stops Shift shortcuts interrupting a fight. Skip if you use these features.", false, true, "",
            &[("HKCU:\\Control Panel\\Accessibility\\StickyKeys", "'Flags'", "String", "'506'"),
              ("HKCU:\\Control Panel\\Accessibility\\Keyboard Response", "'Flags'", "String", "'122'"),
              ("HKCU:\\Control Panel\\Accessibility\\ToggleKeys", "'Flags'", "String", "'58'")]),
        registry("responsiveness", "Reserve less CPU for background tasks",
            "Small effect. Lowers the multimedia scheduler reserve.", true, true, "",
            &[("HKLM:\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile", "'SystemResponsiveness'", "DWord", "10")]),
        registry("foreground-priority", "Favour the active window",
            "Gives the foreground app longer CPU turns. Effect varies.", true, true, "",
            &[("HKLM:\\SYSTEM\\CurrentControlSet\\Control\\PriorityControl", "'Win32PrioritySeparation'", "DWord", "38")]),
        registry("power-throttling", "Turn off power throttling",
            "Uses more battery and heat on laptops.", true, true, "",
            &[("HKLM:\\SYSTEM\\CurrentControlSet\\Control\\Power\\PowerThrottling", "'PowerThrottlingOff'", "DWord", "1")]),
    ]
}
