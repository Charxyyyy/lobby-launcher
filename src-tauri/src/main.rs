#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, WindowEvent,
};

/// Set once the tray icon exists. Hiding on close only makes sense when there
/// is a tray icon to bring the window back, otherwise the window would be
/// impossible to reach.
static TRAY_READY: AtomicBool = AtomicBool::new(false);

/// Bring Lobby back from the tray: show, un-minimize, focus.
fn show_main<R: tauri::Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        // Native folder/file dialogs (Settings → set a launcher folder, and the
        // "Browse…" button in the manual fallback prompt).
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }

            // ---- tray icon -------------------------------------------------
            // Left-click restores the window, the menu has Open + Quit.
            let open = MenuItem::with_id(app, "open", "Open Lobby", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit Lobby", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;

            let mut tray = TrayIconBuilder::with_id("lobby")
                .menu(&menu)
                .tooltip("Lobby")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                });

            // Without the app icon the tray entry is invisible on Windows.
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            TRAY_READY.store(true, Ordering::SeqCst);

            Ok(())
        })
        // Close button ("X"): keep Lobby alive in the tray instead of quitting
        // unless the user turned "Close to tray" off in Settings.
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                if lobby::settings::close_to_tray() && TRAY_READY.load(Ordering::SeqCst) {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            lobby::commands::scan_games,
            lobby::commands::emulator_status,
            lobby::commands::pick_folder,
            lobby::commands::pick_file,
            lobby::commands::save_png,
            lobby::commands::open_folder,
            lobby::commands::open_game_folder,
            lobby::commands::launch_game_with_options,
            lobby::commands::get_launch_options,
            lobby::commands::set_launch_options,
            lobby::commands::set_custom_cover,
            lobby::commands::clear_custom_cover,
            lobby::commands::hide_game,
            lobby::commands::unhide_game,
            lobby::commands::uninstall_game,
            lobby::commands::uninstall_game_action,
            lobby::commands::get_settings,
            lobby::commands::save_settings,
            lobby::integrations::steam_sync_library,
            lobby::integrations::steam_get_integrations,
            lobby::integrations::steam_install,
            lobby::integrations::steam_disconnect,
            lobby::covers::resolve_cover,
            lobby::rom_covers::resolve_rom_cover,
            lobby::downloads::steam_request_install,
            lobby::downloads::get_downloads,
            lobby::downloads::dismiss_download,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lobby");
}
