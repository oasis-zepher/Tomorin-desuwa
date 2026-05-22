pub mod ai;
pub mod commands;
pub mod settings;
pub mod tray;

use tauri::Manager;
use tauri_plugin_window_state::StateFlags;

const WINDOW_STATE_FLAGS: StateFlags = StateFlags::from_bits_retain(
    StateFlags::SIZE.bits()
        | StateFlags::POSITION.bits()
        | StateFlags::MAXIMIZED.bits()
        | StateFlags::DECORATIONS.bits()
        | StateFlags::FULLSCREEN.bits(),
);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .manage(tray::TrayRuntimeState::default())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .skip_initial_state("settings")
                .with_state_flags(WINDOW_STATE_FLAGS)
                .build(),
        )
        .setup(|app| {
            tray::setup_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = window.hide();
                    let app = window.app_handle();
                    let _ = tray::emit_tray_event(&app, tray::TRAY_EVENT_HIDE);
                    let _ = tray::set_pet_status(&app, "hidden");
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::generate_companion_reply,
            commands::get_settings,
            commands::save_settings,
            commands::set_pet_status,
            commands::show_pet_window,
            commands::hide_pet_window,
            commands::toggle_pet_window,
            commands::quit_app,
            commands::open_settings_window,
            commands::toggle_always_on_top,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("error while running tauri application: {error}");
    }
}
