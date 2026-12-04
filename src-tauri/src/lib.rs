mod commands;
mod models;
mod storage;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            app.manage(commands::AppState::new(data_dir));

            // 默认 820×1250，但不超过当前屏幕可用高度的 92%
            if let Some(window) = app.get_webview_window("main") {
                let monitor = window
                    .current_monitor()
                    .ok()
                    .flatten()
                    .or_else(|| window.primary_monitor().ok().flatten());
                if let Some(monitor) = monitor {
                    let scale = monitor.scale_factor();
                    let size = monitor.size();
                    let screen_w = size.width as f64 / scale;
                    let screen_h = size.height as f64 / scale;
                    let w = 820.0_f64.min(screen_w * 0.92);
                    let h = 1250.0_f64.min(screen_h * 0.92);
                    let _ = window.set_size(tauri::LogicalSize::new(w, h));
                    let _ = window.center();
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
