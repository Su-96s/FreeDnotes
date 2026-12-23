use tauri::{
    menu::{MenuBuilder, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager,
};

use crate::commands::{
    create_note_and_open, hide_all_notes, show_open_notes, AppState,
};

const TRAY_ID: &str = "free-dnotes-tray";

pub fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let language = app
        .state::<AppState>()
        .settings()
        .map(|settings| settings.language)
        .unwrap_or_else(|_| "zh-CN".to_string());
    let en = language == "en";

    let new_item = MenuItem::with_id(
        app,
        "tray-new",
        if en { "New note" } else { "新建便签" },
        true,
        None::<&str>,
    )?;
    let show_item = MenuItem::with_id(
        app,
        "tray-show",
        if en { "Show open notes" } else { "显示已打开便签" },
        true,
        None::<&str>,
    )?;
    let hide_item = MenuItem::with_id(
        app,
        "tray-hide",
        if en { "Hide all notes" } else { "隐藏全部便签" },
        true,
        None::<&str>,
    )?;
    let quit_item = MenuItem::with_id(
        app,
        "tray-quit",
        if en { "Quit" } else { "退出" },
        true,
        None::<&str>,
    )?;

    let menu = MenuBuilder::new(app)
        .item(&new_item)
        .item(&show_item)
        .item(&hide_item)
        .separator()
        .item(&quit_item)
        .build()?;

    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(menu))?;
        tray.set_tooltip(Some("FreeDnotes"))?;
        return Ok(());
    }

    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("FreeDnotes")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray-new" => {
                let _ = create_note_and_open(app);
            }
            "tray-show" => {
                let _ = show_open_notes(app);
            }
            "tray-hide" => hide_all_notes(app),
            "tray-quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
            | TrayIconEvent::DoubleClick {
                button: MouseButton::Left,
                ..
            } = event
            {
                let _ = show_open_notes(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    let tray = builder.build(app)?;
    app.manage(tray);
    Ok(())
}
