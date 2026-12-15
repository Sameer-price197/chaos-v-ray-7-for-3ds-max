//! Windows registry read helpers for Chaos V Ray 7 For 3Ds Max.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos V Ray 7 For 3Ds Max";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos V Ray 7 For 3Ds Max";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos V Ray 7 For 3Ds Max") },
        RegValue { name: "Version",     value: String::from("v2.6.17") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos V Ray 7 For 3Ds Max") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos V Ray 7 For 3Ds Max\\uninstall.exe\"") },
    ]
}
