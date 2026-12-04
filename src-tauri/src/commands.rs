use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Manager, State};

use crate::models::{now_iso, Note, Settings};
use crate::storage::Store;

pub struct AppState {
    pub store: Store,
    lock: Mutex<()>,
}

impl AppState {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            store: Store::new(dir),
            lock: Mutex::new(()),
        }
    }

    fn guard(&self) -> Result<std::sync::MutexGuard<'_, ()>, String> {
        self.lock.lock().map_err(|e| e.to_string())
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
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> CmdResult<Settings> {
    let _guard = state.guard()?;
    state.store.save_settings(&settings)?;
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

fn create_note_inner(state: &AppState, color: Option<String>) -> CmdResult<Note> {
    let _guard = state.guard()?;
    let settings = state.store.load_settings()?;
    let note = Note::new(color.unwrap_or(settings.default_color));
    let mut notes = state.store.load_notes()?;
    notes.push(note.clone());
    state.store.save_notes(&notes)?;
    Ok(note)
}

fn open_note_window(app: &AppHandle, note: &Note) -> CmdResult<()> {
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

    let w = if note.width > 0.0 { note.width } else { 820.0 };
    let h = if note.height > 0.0 { note.height } else { 1250.0 };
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
