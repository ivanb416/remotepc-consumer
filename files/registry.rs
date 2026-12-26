//! Windows registry read helpers for Remotepc Consumer.

pub const APP_KEY: &str = "Software\\Remotepc\\Remotepc Consumer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Remotepc Consumer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Remotepc Consumer") },
        RegValue { name: "Version",     value: String::from("v3.0.26") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Remotepc Consumer") },
        RegValue { name: "Publisher",       value: String::from("Remotepc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Remotepc Consumer\\uninstall.exe\"") },
    ]
}
