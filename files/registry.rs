//! Windows registry read helpers for Conceptdraw Pro 14.

pub const APP_KEY: &str = "Software\\Conceptdraw\\Conceptdraw Pro 14";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Conceptdraw Pro 14";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Conceptdraw Pro 14") },
        RegValue { name: "Version",     value: String::from("v4.0.24") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Conceptdraw Pro 14") },
        RegValue { name: "Publisher",       value: String::from("Conceptdraw") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Conceptdraw Pro 14\\uninstall.exe\"") },
    ]
}
