use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, State};

use crate::models::{now_iso, Note, Settings};
use crate::storage::Store;

pub struct AppState {
    pub store: Store,
    lock: Mutex<()>,
    main_note_id: Mutex<Option<String>>,
}

impl AppState {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            store: Store::new(dir),
            lock: Mutex::new(()),
            main_note_id: Mutex::new(None),
        }
    }

    fn guard(&self) -> Result<std::sync::MutexGuard<'_, ()>, String> {
        self.lock.lock().map_err(|e| e.to_string())
    }

    pub fn notes(&self) -> CmdResult<Vec<Note>> {
        let _guard = self.guard()?;
        self.store.load_notes()
    }

    pub fn settings(&self) -> CmdResult<Settings> {
        let _guard = self.guard()?;
        self.store.load_settings()
    }

    pub fn set_main_note(&self, id: Option<String>) {
        if let Ok(mut guard) = self.main_note_id.lock() {
            *guard = id;
        }
    }

    pub fn main_note(&self) -> Option<String> {
        self.main_note_id.lock().ok().and_then(|guard| guard.clone())
    }
}

type CmdResult<T> = Result<T, String>;

#[tauri::command]
pub fn list_notes(state: State<'_, AppState>) -> CmdResult<Vec<Note>> {
    let _guard = state.guard()?;
    state.store.load_notes()
}

#[tauri::command]
pub fn get_note(state: State<'_, AppState>, id: String) -> CmdResult<Note> {
    let _guard = state.guard()?;
    state
        .store
        .load_notes()?
        .into_iter()
        .find(|note| note.id == id)
        .ok_or_else(|| format!("便签不存在: {id}"))
}

#[tauri::command]
pub fn create_note(state: State<'_, AppState>, color: Option<String>) -> CmdResult<Note> {
    let _guard = state.guard()?;
    let settings = state.store.load_settings()?;
    let note = Note::new(color.unwrap_or(settings.default_color));

    let mut notes = state.store.load_notes()?;
    notes.push(note.clone());
    state.store.save_notes(&notes)?;
    Ok(note)
}

#[tauri::command]
pub fn save_note(state: State<'_, AppState>, mut note: Note) -> CmdResult<Note> {
    let _guard = state.guard()?;
    let mut notes = state.store.load_notes()?;

    let existing = notes
        .iter_mut()
        .find(|item| item.id == note.id)
        .ok_or_else(|| format!("便签不存在: {}", note.id))?;

    note.updated_at = now_iso();
    *existing = note.clone();
    state.store.save_notes(&notes)?;
    Ok(note)
}

#[tauri::command]
pub fn delete_note(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let _guard = state.guard()?;
    let mut notes = state.store.load_notes()?;
    let before = notes.len();
    notes.retain(|note| note.id != id);

    if notes.len() == before {
        return Err(format!("便签不存在: {id}"));
    }
    state.store.save_notes(&notes)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> CmdResult<Settings> {
    let _guard = state.guard()?;
    state.store.load_settings()
}

#[tauri::command]
pub fn set_main_note(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    state.set_main_note(Some(id));
    Ok(())
}

#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> CmdResult<Settings> {
    {
        let _guard = state.guard()?;
        state.store.save_settings(&settings)?;
    }
    let _ = crate::tray::build_tray(&app);
    Ok(settings)
}

/// 创建便签并打开一个对应的独立窗口（固定在主屏幕居中）。
/// 必须使用 async：同步命令运行在事件循环线程上，builder.build() 会等待主线程，造成死锁。
#[tauri::command]
pub async fn create_note_window(app: AppHandle, color: Option<String>) -> CmdResult<Note> {
    let note = {
        let state = app.state::<AppState>();
        create_note_inner(&state, color)?
    };
    open_note_window(&app, &note)?;
    Ok(note)
}

pub(crate) fn create_note_and_open(app: &AppHandle) -> CmdResult<Note> {
    let note = {
        let state = app.state::<AppState>();
        create_note_inner(&state, None)?
    };
    open_note_window(app, &note)?;
    Ok(note)
}

/// 显示所有便签：主窗口负责的便签直接显示主窗口，其余便签按需打开/显示。
pub(crate) fn show_all_notes(app: &AppHandle) -> CmdResult<()> {
    let state = app.state::<AppState>();
    let notes = state.notes()?;
    let main_id = state.main_note();

    if notes.is_empty() {
        return create_note_and_open(app).map(|_| ());
    }

    let mut shown = false;

    for note in notes {
        if main_id.as_deref() == Some(note.id.as_str()) {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            } else {
                let _ = open_note_window(app, &note);
            }
            shown = true;
            continue;
        }

        // 空白便签不批量弹出，避免一次打开一堆空窗口
        if is_blank_html(&note.content_html) {
            continue;
        }

        let label = format!("note-{}", note.id);
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.show();
            let _ = window.set_focus();
        } else {
            let _ = open_note_window(app, &note);
        }
        shown = true;
    }

    if !shown {
        return create_note_and_open(app).map(|_| ());
    }
    Ok(())
}

fn is_blank_html(html: &str) -> bool {
    let mut text = String::new();
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(ch),
            _ => {}
        }
    }
    text.trim().is_empty()
}

pub(crate) fn hide_all_notes(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label == "main" || label.starts_with("note-") {
            let _ = window.hide();
        }
    }
}

fn create_note_inner(state: &AppState, color: Option<String>) -> CmdResult<Note> {
    let _guard = state.guard()?;
    let settings = state.store.load_settings()?;
    let note = Note::new(color.unwrap_or(settings.default_color));
    let mut notes = state.store.load_notes()?;
    notes.push(note.clone());
    state.store.save_notes(&notes)?;
    Ok(note)
}

pub(crate) fn open_note_window(app: &AppHandle, note: &Note) -> CmdResult<()> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};

    let label = format!("note-{}", note.id);
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    // 主屏幕尺寸 → 居中定位
    let (screen_w, screen_h) = app
        .primary_monitor()
        .ok()
        .flatten()
        .and_then(|m| {
            let scale = m.scale_factor();
            let psize = m.size();
            Some((psize.width as f64 / scale, psize.height as f64 / scale))
        })
        .unwrap_or((1920.0, 1080.0));

    let w = if note.width > 0.0 { note.width } else { 520.0 };
    let h = if note.height > 0.0 { note.height } else { 640.0 };
    // 新窗口依次错开，避免和已有窗口完全叠在同一位置
    let cascade = app.webview_windows().len() as f64 * 28.0;

    let x = if note.x != 0.0 || note.y != 0.0 {
        note.x
    } else {
        (screen_w - w) / 2.0 + cascade
    };
    let y = if note.x != 0.0 || note.y != 0.0 {
        note.y
    } else {
        (screen_h - h) / 2.0 + cascade
    };
    let x = x.min((screen_w - w).max(0.0)).max(0.0);
    let y = y.min((screen_h - h).max(0.0)).max(0.0);

    let url = WebviewUrl::App(format!("/index.html?noteId={}", note.id).into());

    let mut builder = WebviewWindowBuilder::new(app, label, url)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .inner_size(w, h)
        .position(x, y)
        .resizable(true)
        .min_inner_size(360.0, 400.0)
        .title("FreeDnotes")
        .focused(true);

    if cfg!(target_os = "windows") {
        builder = builder.skip_taskbar(true);
    }

    let win = builder.build().map_err(|e| format!("创建窗口失败: {e}"))?;
    let _ = win.set_always_on_top(note.pinned);
    Ok(())
}
