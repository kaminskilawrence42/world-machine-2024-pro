//! Windows registry read helpers for World Machine 2024 Pro.

pub const APP_KEY: &str = "Software\\World\\World Machine 2024 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\World Machine 2024 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\World Machine 2024 Pro") },
        RegValue { name: "Version",     value: String::from("v3.6.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("World Machine 2024 Pro") },
        RegValue { name: "Publisher",       value: String::from("World") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\World Machine 2024 Pro\\uninstall.exe\"") },
    ]
}
