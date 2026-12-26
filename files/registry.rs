//! Windows registry read helpers for Enb Series Standalone.

pub const APP_KEY: &str = "Software\\Enb\\Enb Series Standalone";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Enb Series Standalone";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Enb Series Standalone") },
        RegValue { name: "Version",     value: String::from("v3.4.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Enb Series Standalone") },
        RegValue { name: "Publisher",       value: String::from("Enb") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Enb Series Standalone\\uninstall.exe\"") },
    ]
}
