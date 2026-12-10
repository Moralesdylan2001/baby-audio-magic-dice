//! Windows registry read helpers for Baby Audio Magic Dice.

pub const APP_KEY: &str = "Software\\Baby\\Baby Audio Magic Dice";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Baby Audio Magic Dice";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Baby Audio Magic Dice") },
        RegValue { name: "Version",     value: String::from("v2.9.21") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Baby Audio Magic Dice") },
        RegValue { name: "Publisher",       value: String::from("Baby") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Baby Audio Magic Dice\\uninstall.exe\"") },
    ]
}
