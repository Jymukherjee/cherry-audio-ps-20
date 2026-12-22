//! Windows registry read helpers for Cherry Audio Ps 20.

pub const APP_KEY: &str = "Software\\Cherry\\Cherry Audio Ps 20";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cherry Audio Ps 20";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cherry Audio Ps 20") },
        RegValue { name: "Version",     value: String::from("v4.5.5") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cherry Audio Ps 20") },
        RegValue { name: "Publisher",       value: String::from("Cherry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cherry Audio Ps 20\\uninstall.exe\"") },
    ]
}
