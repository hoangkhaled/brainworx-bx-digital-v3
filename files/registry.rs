//! Windows registry read helpers for Brainworx Bx Digital V3.

pub const APP_KEY: &str = "Software\\Brainworx\\Brainworx Bx Digital V3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Brainworx Bx Digital V3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Brainworx Bx Digital V3") },
        RegValue { name: "Version",     value: String::from("v3.1.4") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Brainworx Bx Digital V3") },
        RegValue { name: "Publisher",       value: String::from("Brainworx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Brainworx Bx Digital V3\\uninstall.exe\"") },
    ]
}
