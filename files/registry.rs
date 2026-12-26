//! Windows registry read helpers for Github Desktop Portable.

pub const APP_KEY: &str = "Software\\Github\\Github Desktop Portable";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Github Desktop Portable";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Github Desktop Portable") },
        RegValue { name: "Version",     value: String::from("v4.0.19") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Github Desktop Portable") },
        RegValue { name: "Publisher",       value: String::from("Github") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Github Desktop Portable\\uninstall.exe\"") },
    ]
}
