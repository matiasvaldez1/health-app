use crate::models::AppSettings;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const KEYRING_SERVICE: &str = "com.matiasvaldez.health-tracker";
const KEYRING_USER: &str = "claude_api_key";

#[derive(Debug, Serialize, Deserialize, Default)]
struct DiskConfig {
    #[serde(default)]
    weight_goal: Option<f64>,
    #[serde(default)]
    reminders: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    api_key: Option<String>,
}

fn config_path() -> PathBuf {
    let mut path = crate::db::get_db_path();
    path.pop();
    path.push("config.json");
    path
}

fn read_disk() -> DiskConfig {
    let path = config_path();
    if !path.exists() {
        return DiskConfig::default();
    }
    let data = std::fs::read_to_string(&path).unwrap_or_default();
    serde_json::from_str(&data).unwrap_or_default()
}

fn write_disk(cfg: &DiskConfig) -> Result<(), String> {
    let path = config_path();
    let data = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(&path, data).map_err(|e| e.to_string())
}

fn keyring_entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER).map_err(|e| e.to_string())
}

pub fn get_api_key() -> Option<String> {
    if let Ok(entry) = keyring_entry() {
        if let Ok(secret) = entry.get_password() {
            if !secret.is_empty() {
                return Some(secret);
            }
        }
    }
    // One-shot migration: lift plaintext key out of config.json into the keychain.
    let mut disk = read_disk();
    if let Some(legacy) = disk.api_key.take() {
        let trimmed = legacy.trim();
        if !trimmed.is_empty() {
            if let Ok(entry) = keyring_entry() {
                let _ = entry.set_password(trimmed);
            }
            let _ = write_disk(&disk);
            return Some(trimmed.to_string());
        }
        let _ = write_disk(&disk);
    }
    None
}

pub fn set_api_key(key: &str) -> Result<(), String> {
    let entry = keyring_entry()?;
    entry.set_password(key).map_err(|e| e.to_string())
}

pub fn has_api_key() -> bool {
    get_api_key().is_some()
}

pub fn load_masked_settings() -> AppSettings {
    let disk = read_disk();
    let api_key = get_api_key().map(|k| {
        if k.len() > 8 {
            format!("{}...{}", &k[..4], &k[k.len() - 4..])
        } else {
            k
        }
    });
    AppSettings {
        api_key,
        weight_goal: disk.weight_goal,
        reminders: Some(disk.reminders),
    }
}

pub fn save_settings(incoming: AppSettings) -> Result<(), String> {
    if let Some(key) = incoming.api_key {
        let trimmed = key.trim();
        if !trimmed.is_empty() {
            set_api_key(trimmed)?;
        }
    }
    if incoming.weight_goal.is_some() || incoming.reminders.is_some() {
        let mut disk = read_disk();
        if incoming.weight_goal.is_some() {
            disk.weight_goal = incoming.weight_goal;
        }
        if let Some(reminders) = incoming.reminders {
            disk.reminders = reminders;
        }
        disk.api_key = None;
        write_disk(&disk)?;
    }
    Ok(())
}

pub fn reminders_enabled() -> bool {
    read_disk().reminders
}
