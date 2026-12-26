//! Windows registry read helpers for Freearc Portable.

pub const APP_KEY: &str = "Software\\Freearc\\Freearc Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Freearc Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Freearc Portable") },
        RegValue { name: "Version",     value: String::from("v1.1.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Freearc Portable") },
        RegValue { name: "Publisher",       value: String::from("Freearc") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Freearc Portable\\uninstall.exe\"") },
    ]
}
