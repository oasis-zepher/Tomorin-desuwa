use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::ai::{AISettings, CompanionReply, CompanionReplyRequest};
use crate::settings::AppSettings;

#[tauri::command]
pub async fn generate_companion_reply(
    request: CompanionReplyRequest,
    settings: AISettings,
) -> Result<CompanionReply, String> {
    crate::ai::generate_companion_reply(request, settings).await
}

#[tauri::command]
pub async fn get_settings(app: AppHandle) -> Result<AppSettings, String> {
    crate::settings::load_settings(&app)
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, settings: AppSettings) -> Result<(), String> {
    crate::settings::save_settings(&app, &settings)
}

#[tauri::command]
pub async fn set_pet_status(app: AppHandle, status: String) -> Result<(), String> {
    crate::tray::set_pet_status(&app, &status)
}

#[tauri::command]
pub async fn show_pet_window(app: AppHandle) -> Result<(), String> {
    show_main_window(&app)?;
    crate::tray::emit_tray_event(&app, crate::tray::TRAY_EVENT_SHOW)?;
    crate::tray::set_pet_status(&app, "idle")
}

#[tauri::command]
pub async fn hide_pet_window(app: AppHandle) -> Result<(), String> {
    hide_main_window(&app)?;
    crate::tray::emit_tray_event(&app, crate::tray::TRAY_EVENT_HIDE)?;
    crate::tray::set_pet_status(&app, "hidden")
}

#[tauri::command]
pub async fn toggle_pet_window(app: AppHandle) -> Result<(), String> {
    toggle_main_window(&app)
}

#[tauri::command]
pub async fn quit_app(app: AppHandle) -> Result<(), String> {
    app.exit(0);
    Ok(())
}

#[tauri::command]
pub async fn open_settings_window(app: AppHandle) -> Result<(), String> {
    open_settings(&app)
}

#[tauri::command]
pub async fn toggle_always_on_top(app: AppHandle) -> Result<bool, String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found.".to_string())?;
    let next = !window
        .is_always_on_top()
        .map_err(|error| format!("Failed to read always-on-top state: {error}"))?;
    window
        .set_always_on_top(next)
        .map_err(|error| format!("Failed to update always-on-top state: {error}"))?;
    Ok(next)
}

pub fn show_main_window(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found.".to_string())?;
    window
        .show()
        .map_err(|error| format!("Failed to show pet window: {error}"))?;
    window
        .set_focus()
        .map_err(|error| format!("Failed to focus pet window: {error}"))?;
    Ok(())
}

pub fn hide_main_window(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found.".to_string())?;
    window
        .hide()
        .map_err(|error| format!("Failed to hide pet window: {error}"))
}

pub fn toggle_main_window(app: &AppHandle) -> Result<(), String> {
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "Main window not found.".to_string())?;
    let is_visible = window
        .is_visible()
        .map_err(|error| format!("Failed to read pet window visibility: {error}"))?;

    if is_visible {
        hide_main_window(app)?;
        crate::tray::emit_tray_event(app, crate::tray::TRAY_EVENT_HIDE)?;
        crate::tray::set_pet_status(app, "hidden")
    } else {
        show_main_window(app)?;
        crate::tray::emit_tray_event(app, crate::tray::TRAY_EVENT_SHOW)?;
        crate::tray::set_pet_status(app, "idle")
    }
}

pub fn open_settings(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("settings") {
        window
            .show()
            .map_err(|error| format!("Failed to show settings window: {error}"))?;
        window
            .set_focus()
            .map_err(|error| format!("Failed to focus settings window: {error}"))?;
        return Ok(());
    }

    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "settings")
        .cloned();

    if let Some(config) = config {
        WebviewWindowBuilder::from_config(app, &config)
            .map_err(|error| format!("Failed to create settings window: {error}"))?
            .build()
            .map_err(|error| format!("Failed to build settings window: {error}"))?;
    } else {
        WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
            .title("Tomorin Companion Settings")
            .inner_size(480.0, 560.0)
            .resizable(false)
            .decorations(true)
            .transparent(false)
            .build()
            .map_err(|error| format!("Failed to build settings window: {error}"))?;
    }

    Ok(())
}
