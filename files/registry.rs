//! Windows registry read helpers for Foundry Hiero 16.

pub const APP_KEY: &str = "Software\\Foundry\\Foundry Hiero 16";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Foundry Hiero 16";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Foundry Hiero 16") },
        RegValue { name: "Version",     value: String::from("v2.3.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Foundry Hiero 16") },
        RegValue { name: "Publisher",       value: String::from("Foundry") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Foundry Hiero 16\\uninstall.exe\"") },
    ]
}
