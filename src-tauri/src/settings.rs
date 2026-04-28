use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::ai::AISettings;

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct AppSettings {
    pub ai: AISettings,
}

pub fn load_settings(app: &AppHandle) -> Result<AppSettings, String> {
    let path = settings_path(app)?;

    if !path.exists() {
        return Ok(AppSettings::default());
    }

    let text =
        fs::read_to_string(&path).map_err(|error| format!("Failed to read settings: {error}"))?;

    match serde_json::from_str(&text) {
        Ok(settings) => Ok(settings),
        Err(_) => Ok(AppSettings::default()),
    }
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app)?;
    let temp_path = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(settings)
        .map_err(|error| format!("Failed to serialize settings: {error}"))?;

    fs::write(&temp_path, text).map_err(|error| format!("Failed to save settings: {error}"))?;

    if fs::rename(&temp_path, &path).is_ok() {
        return Ok(());
    }

    if path.exists() {
        fs::remove_file(&path).map_err(|error| format!("Failed to replace settings: {error}"))?;
    }

    fs::rename(&temp_path, path).map_err(|error| format!("Failed to replace settings: {error}"))
}

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("Failed to resolve app config dir: {error}"))?;

    fs::create_dir_all(&dir)
        .map_err(|error| format!("Failed to create app config dir: {error}"))?;

    Ok(dir.join("settings.json"))
}
