use std::sync::Mutex;

use tauri::image::Image;
use tauri::menu::MenuBuilder;
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{App, AppHandle, Emitter, Manager};

pub const TRAY_ID: &str = "tomorin-companion-tray";
pub const TRAY_EVENT_SHOW: &str = "tray://show";
pub const TRAY_EVENT_HIDE: &str = "tray://hide";
pub const TRAY_EVENT_SLEEP: &str = "tray://sleep";
pub const TRAY_EVENT_WAKE: &str = "tray://wake";
pub const TRAY_EVENT_PAUSE: &str = "tray://pause";
pub const TRAY_EVENT_RESUME: &str = "tray://resume";
pub const TRAY_EVENT_OPEN_SETTINGS: &str = "tray://open-settings";
pub const TRAY_EVENT_TEST_AI: &str = "tray://test-ai";

#[derive(Default)]
pub struct TrayRuntimeState {
    pub status: Mutex<String>,
}

pub fn setup_tray(app: &mut App) -> tauri::Result<()> {
    let menu = MenuBuilder::new(app)
        .text("show_hide", "Show / Hide Pet")
        .text("wake_sleep", "Wake / Sleep")
        .text("pause_resume", "Pause / Resume Animation")
        .text("always_on_top", "Always on Top: On / Off")
        .separator()
        .text("settings", "Settings")
        .text("test_ai", "Test AI")
        .separator()
        .text("quit", "Quit")
        .build()?;

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(create_tray_icon())
        .icon_as_template(true)
        .tooltip("Tomorin Companion — idle")
        .title("✦ idle")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(handle_menu_event)
        .on_tray_icon_event(handle_tray_icon_event)
        .build(app)?;

    Ok(())
}

pub fn set_pet_status(app: &AppHandle, status: &str) -> Result<(), String> {
    if let Some(state) = app.try_state::<TrayRuntimeState>() {
        if let Ok(mut current) = state.status.lock() {
            *current = status.to_string();
        }
    }

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let tooltip = format!("Tomorin Companion — {status}");
        let title = tray_title(status);
        tray.set_tooltip(Some(tooltip))
            .map_err(|error| format!("Failed to update tray tooltip: {error}"))?;
        tray.set_title(Some(title))
            .map_err(|error| format!("Failed to update tray title: {error}"))?;
    }

    Ok(())
}

pub fn emit_tray_event(app: &AppHandle, event: &str) -> Result<(), String> {
    app.emit(event, ())
        .map_err(|error| format!("Failed to emit tray event: {error}"))
}

fn handle_menu_event(app: &AppHandle, event: tauri::menu::MenuEvent) {
    match event.id().as_ref() {
        "show_hide" => {
            let _ = crate::commands::toggle_main_window(app);
        }
        "wake_sleep" => {
            let status = current_status(app);
            if status == "sleeping" {
                let _ = emit_tray_event(app, TRAY_EVENT_WAKE);
                let _ = set_pet_status(app, "idle");
            } else {
                let _ = emit_tray_event(app, TRAY_EVENT_SLEEP);
                let _ = set_pet_status(app, "sleeping");
            }
        }
        "pause_resume" => {
            let status = current_status(app);
            if status == "paused" {
                let _ = emit_tray_event(app, TRAY_EVENT_RESUME);
                let _ = set_pet_status(app, "idle");
            } else {
                let _ = emit_tray_event(app, TRAY_EVENT_PAUSE);
                let _ = set_pet_status(app, "paused");
            }
        }
        "always_on_top" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = crate::commands::toggle_always_on_top(app).await;
            });
        }
        "settings" => {
            let app = app.clone();
            tauri::async_runtime::spawn(async move {
                let _ = crate::commands::open_settings_window(app).await;
            });
        }
        "test_ai" => {
            let _ = crate::commands::show_main_window(app);
            let _ = emit_tray_event(app, TRAY_EVENT_TEST_AI);
        }
        "quit" => {
            app.exit(0);
        }
        _ => {}
    }
}

fn handle_tray_icon_event(_tray: &tauri::tray::TrayIcon, event: TrayIconEvent) {
    if let TrayIconEvent::Click {
        button: MouseButton::Left,
        button_state: MouseButtonState::Down,
        ..
    } = event
    {
        let app = _tray.app_handle().clone();
        let _ = crate::commands::toggle_main_window(&app);
    }
}

fn current_status(app: &AppHandle) -> String {
    app.try_state::<TrayRuntimeState>()
        .and_then(|state| state.status.lock().ok().map(|status| status.clone()))
        .filter(|status| !status.is_empty())
        .unwrap_or_else(|| "idle".to_string())
}

fn tray_title(status: &str) -> String {
    match status {
        "sleeping" => "zzz".to_string(),
        "thinking" => "…".to_string(),
        "error" => "!".to_string(),
        "paused" => "pause".to_string(),
        "hidden" => "hide".to_string(),
        _ => format!("✦ {status}"),
    }
}

fn create_tray_icon() -> Image<'static> {
    let width = 32;
    let height = 32;
    let mut rgba = vec![0_u8; width * height * 4];

    for y in 0..height {
        for x in 0..width {
            let index = (y * width + x) * 4;
            let dx = x as i32 - 16;
            let dy = y as i32 - 16;
            let distance = dx.abs() + dy.abs();
            let in_star =
                distance < 10 || (dx.abs() < 4 && dy.abs() < 14) || (dy.abs() < 4 && dx.abs() < 14);

            if in_star {
                rgba[index] = 227;
                rgba[index + 1] = 188;
                rgba[index + 2] = 95;
                rgba[index + 3] = 255;
            }
        }
    }

    Image::new_owned(rgba, width as u32, height as u32)
}
