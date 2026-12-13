//! Windows registry read helpers for Goodhertz Trem Control.

pub const APP_KEY: &str = "Software\\Goodhertz\\Goodhertz Trem Control";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Goodhertz Trem Control";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Goodhertz Trem Control") },
        RegValue { name: "Version",     value: String::from("v1.1.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Goodhertz Trem Control") },
        RegValue { name: "Publisher",       value: String::from("Goodhertz") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Goodhertz Trem Control\\uninstall.exe\"") },
    ]
}
