//! Windows registry read helpers for Garritan Cfx Concert Grand.

pub const APP_KEY: &str = "Software\\Garritan\\Garritan Cfx Concert Grand";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Garritan Cfx Concert Grand";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Garritan Cfx Concert Grand") },
        RegValue { name: "Version",     value: String::from("v1.2.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Garritan Cfx Concert Grand") },
        RegValue { name: "Publisher",       value: String::from("Garritan") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Garritan Cfx Concert Grand\\uninstall.exe\"") },
    ]
}
