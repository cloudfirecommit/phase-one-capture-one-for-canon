//! Windows registry read helpers for Phase One Capture One For Canon.

pub const APP_KEY: &str = "Software\\Phase\\Phase One Capture One For Canon";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Phase One Capture One For Canon";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Phase One Capture One For Canon") },
        RegValue { name: "Version",     value: String::from("v2.5.28") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Phase One Capture One For Canon") },
        RegValue { name: "Publisher",       value: String::from("Phase") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Phase One Capture One For Canon\\uninstall.exe\"") },
    ]
}
