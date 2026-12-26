//! Windows registry read helpers for Livedrive Business Express.

pub const APP_KEY: &str = "Software\\Livedrive\\Livedrive Business Express";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Livedrive Business Express";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Livedrive Business Express") },
        RegValue { name: "Version",     value: String::from("v4.1.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Livedrive Business Express") },
        RegValue { name: "Publisher",       value: String::from("Livedrive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Livedrive Business Express\\uninstall.exe\"") },
    ]
}
