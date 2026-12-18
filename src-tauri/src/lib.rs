mod commands;
mod editors;
mod git;
mod metrics;
mod models;
mod process;
mod storage;

use models::NimboSettings;
use process::AppState;
use tauri::{
    Manager, WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, TrayIconBuilder, TrayIconEvent},
};

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if let Err(error) = window.show() {
            eprintln!("Failed to show main window: {error}");
        }
        if let Err(error) = window.unminimize() {
            eprintln!("Failed to restore main window: {error}");
        }
        if let Err(error) = window.set_focus() {
            eprintln!("Failed to focus main window: {error}");
        }
    }
}

pub(crate) fn tray_menu(
    app: &impl Manager<tauri::Wry>,
    locale: &str,
) -> tauri::Result<Menu<tauri::Wry>> {
    let (show_label, stop_label, quit_label) = if locale == "en-US" {
        (
            "Show Nimbo Terminal",
            "Stop all services",
            "Quit Nimbo Terminal",
        )
    } else {
        ("显示 Nimbo Terminal", "停止所有服务", "退出 Nimbo Terminal")
    };
    let show = MenuItem::with_id(app, "show", show_label, true, None::<&str>)?;
    let stop = MenuItem::with_id(app, "stop", stop_label, true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", quit_label, true, None::<&str>)?;
    Menu::with_items(app, &[&show, &stop, &quit])
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let locale = app
        .state::<AppState>()
        .settings
        .lock()
        .map(|s| s.locale.clone())
        .unwrap_or_else(|_| "zh-CN".into());
    let menu = tray_menu(app, &locale)?;
    let mut tray = TrayIconBuilder::with_id("nimbo-tray")
        .menu(&menu)
        .tooltip("Nimbo Terminal")
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::DoubleClick {
                    button: MouseButton::Left,
                    ..
                }
            ) {
                show_main_window(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "stop" => process::stop_all(app, &app.state::<AppState>()),
            "quit" => {
                process::stop_all(app, &app.state::<AppState>());
                app.exit(0);
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::load_settings,
            commands::settings_file_path,
            commands::list_package_scripts,
            commands::list_project_branches,
            commands::get_current_branch,
            commands::get_app_resource_usage,
            commands::switch_project_branch,
            commands::list_installed_editors,
            commands::open_project_in_editor,
            commands::save_project,
            commands::delete_project,
            commands::select_project,
            commands::reorder_projects,
            commands::select_command,
            commands::set_close_to_tray,
            commands::set_locale,
            commands::list_sessions,
            commands::start_command,
            commands::open_terminal,
            commands::write_terminal,
            commands::resize_terminal,
            commands::stop_session,
            commands::reload_session,
        ])
        .setup(|app| {
            let settings = storage::load(app.handle()).unwrap_or_else(|error| {
                eprintln!("Failed to load Nimbo settings: {error}");
                NimboSettings::default()
            });
            *app.state::<AppState>()
                .settings
                .lock()
                .expect("settings lock") = settings;
            build_tray(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<AppState>();
                let close_to_tray = state
                    .settings
                    .lock()
                    .map(|settings| settings.close_to_tray)
                    .unwrap_or(true);
                if close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                } else {
                    process::stop_all(&window.app_handle(), &state);
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Nimbo Terminal");
}
