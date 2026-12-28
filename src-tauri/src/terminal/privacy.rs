//! Privacy pack
use super::{registry, Tweak};

pub fn tweaks() -> Vec<Tweak> {
    vec![
        registry("ad-id", "Turn off advertising ID",
            "Apps can't use your ID for personalised ads.", false, false, "",
            &[("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\AdvertisingInfo", "'Enabled'", "DWord", "0")]),
        registry("tailored", "Turn off tailored experiences",
            "Diagnostic data isn't used for tips and ads.", false, false, "",
            &[("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Privacy", "'TailoredExperiencesWithDiagnosticDataEnabled'", "DWord", "0")]),
        registry("diagnostics", "Send required diagnostic data only",
            "Stops optional diagnostic data.", true, false, "",
            &[("HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\DataCollection", "'AllowTelemetry'", "DWord", "1")]),
        registry("activity", "Turn off activity history",
            "Windows stops publishing and uploading activity.", true, false, "",
            &[("HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "'PublishUserActivities'", "DWord", "0"),
              ("HKLM:\\SOFTWARE\\Policies\\Microsoft\\Windows\\System", "'UploadUserActivities'", "DWord", "0")]),
        registry("suggestions", "Turn off Windows suggestions",
            "Fewer promoted apps and tips.", false, false, "",
            &[("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "'SystemPaneSuggestionsEnabled'", "DWord", "0"),
              ("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "'SilentInstalledAppsEnabled'", "DWord", "0"),
              ("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "'SubscribedContent-338388Enabled'", "DWord", "0"),
              ("HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\ContentDeliveryManager", "'SubscribedContent-338389Enabled'", "DWord", "0")]),
        registry("web-search", "Turn off web results in Start",
            "Start search suggestions stop going online.", true, false, "",
            &[("HKCU:\\Software\\Policies\\Microsoft\\Windows\\Explorer", "'DisableSearchBoxSuggestions'", "DWord", "1")]),
        registry("typing-data", "Turn off inking and typing collection",
            "Personalised typing suggestions get weaker.", false, false, "",
            &[("HKCU:\\Software\\Microsoft\\InputPersonalization", "'RestrictImplicitTextCollection'", "DWord", "1"),
              ("HKCU:\\Software\\Microsoft\\InputPersonalization", "'RestrictImplicitInkCollection'", "DWord", "1")]),
        registry("language-list", "Hide your language list from websites",
            "Sites can't read it for local content.", false, false, "",
            &[("HKCU:\\Control Panel\\International\\User Profile", "'HttpAcceptLanguageOptOut'", "DWord", "1")]),
        registry("feedback", "Stop feedback prompts",
            "Windows stops asking for feedback.", false, false, "",
            &[("HKCU:\\Software\\Microsoft\\Siuf\\Rules", "'NumberOfSIUFInPeriod'", "DWord", "0")]),
    ]
}
