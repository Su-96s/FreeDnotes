mod archive;
mod commands;
mod models;
mod storage;
mod tray;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // 单实例插件必须第一个注册
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            let _ = commands::show_all_notes(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        // 点击关闭按钮 / Alt+F4 时隐藏到托盘，不退出应用
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let state = commands::AppState::new(data_dir)?;

            // 旧版本便签从未进过历史库，升级后补录一次，不覆盖已有快照。
            if let Ok(notes) = state.store.load_notes() {
                let _ = state.archive.backfill(&notes);
            }
            app.manage(state);
            tray::build_tray(app.handle())?;

            // 开机自启时隐藏到托盘
            if std::env::args().any(|arg| arg == "--hidden") {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_notes,
            commands::get_note,
            commands::create_note,
            commands::save_note,
            commands::delete_note,
            commands::get_settings,
            commands::save_settings,
            commands::create_note_window,
            commands::set_main_note,
            commands::save_note_to_archive,
            commands::list_archived_notes,
            commands::delete_archived_note,
            commands::restore_archived_note,
            commands::open_history_window,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            // 所有窗口关闭时保持托盘运行；只有显式退出（app.exit）才允许结束进程
            if let tauri::RunEvent::ExitRequested { code, api, .. } = event {
                if code.is_none() {
                    api.prevent_exit();
                }
            }
        });
}
