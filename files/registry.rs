//! Windows registry read helpers for Global Mapper.

pub const APP_KEY: &str = "Software\\Global\\Global Mapper";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Global Mapper";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Global Mapper") },
        RegValue { name: "Version",     value: String::from("v4.1.4") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Global Mapper") },
        RegValue { name: "Publisher",       value: String::from("Global") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Global Mapper\\uninstall.exe\"") },
    ]
}
