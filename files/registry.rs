//! Windows registry read helpers for Corel Draw Home Student 2023.

pub const APP_KEY: &str = "Software\\Corel\\Corel Draw Home Student 2023";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Corel Draw Home Student 2023";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Corel Draw Home Student 2023") },
        RegValue { name: "Version",     value: String::from("v2.0.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Corel Draw Home Student 2023") },
        RegValue { name: "Publisher",       value: String::from("Corel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Corel Draw Home Student 2023\\uninstall.exe\"") },
    ]
}
