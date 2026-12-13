use crate::models::AppSettings;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default)]
struct DiskConfig {
    #[serde(default)]
    weight_goal: Option<f64>,
    #[serde(default)]
    reminders: bool,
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

pub fn load_settings() -> AppSettings {
    let disk = read_disk();
    AppSettings {
        weight_goal: disk.weight_goal,
        reminders: Some(disk.reminders),
    }
}

pub fn save_settings(incoming: AppSettings) -> Result<(), String> {
    let mut disk = read_disk();
    if incoming.weight_goal.is_some() {
        disk.weight_goal = incoming.weight_goal;
    }
    if let Some(reminders) = incoming.reminders {
        disk.reminders = reminders;
    }
    write_disk(&disk)
}

pub fn reminders_enabled() -> bool {
    read_disk().reminders
}
