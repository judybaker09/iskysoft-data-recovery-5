//! Windows registry read helpers for Iskysoft Data Recovery 5.

pub const APP_KEY: &str = "Software\\Iskysoft\\Iskysoft Data Recovery 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Iskysoft Data Recovery 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Iskysoft Data Recovery 5") },
        RegValue { name: "Version",     value: String::from("v3.0.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Iskysoft Data Recovery 5") },
        RegValue { name: "Publisher",       value: String::from("Iskysoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Iskysoft Data Recovery 5\\uninstall.exe\"") },
    ]
}
