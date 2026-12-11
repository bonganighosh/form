//! Windows registry read helpers for Form.

pub const APP_KEY: &str = "Software\\Form\\Form";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Form";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Form") },
        RegValue { name: "Version",     value: String::from("v2.5.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Form") },
        RegValue { name: "Publisher",       value: String::from("Form") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Form\\uninstall.exe\"") },
    ]
}
