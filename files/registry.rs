//! Windows registry read helpers for Luma Dream Machine 2026.

pub const APP_KEY: &str = "Software\\Luma\\Luma Dream Machine 2026";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Luma Dream Machine 2026";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Luma Dream Machine 2026") },
        RegValue { name: "Version",     value: String::from("v4.1.20") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Luma Dream Machine 2026") },
        RegValue { name: "Publisher",       value: String::from("Luma") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Luma Dream Machine 2026\\uninstall.exe\"") },
    ]
}
