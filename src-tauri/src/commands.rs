use std::path::PathBuf;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::archive::{Archive, ArchiveRecord};
use crate::models::{now_iso, Note, Settings};
use crate::storage::Store;

pub struct AppState {
    pub store: Store,
    pub archive: Archive,
    data_dir: PathBuf,
    lock: Mutex<()>,
    main_note_id: Mutex<Option<String>>,
}

impl AppState {
    pub fn new(dir: PathBuf) -> Result<Self, String> {
        Ok(Self {
            store: Store::new(dir.clone()),
            archive: Archive::new(dir.clone())?,
            data_dir: dir,
            lock: Mutex::new(()),
            main_note_id: Mutex::new(None),
        })
    }

    fn guard(&self) -> Result<std::sync::MutexGuard<'_, ()>, String> {
        self.lock.lock().map_err(|e| e.to_string())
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
pub fn save_note(app: AppHandle, state: State<'_, AppState>, note: Note) -> CmdResult<Note> {
    let (note, archived) = save_note_inner(state.inner(), note, false)?;
    if archived.is_some() {
        let _ = app.emit("archive-changed", ());
    }
    Ok(note)
}

/// 写入活跃数据；正文或颜色变化时同步刷新历史快照。
/// 只移动/缩放窗口不会触发归档，避免历史排序被位置变化打乱。
fn save_note_inner(
    state: &AppState,
    mut note: Note,
    force_archive: bool,
) -> CmdResult<(Note, Option<ArchiveRecord>)> {
    let _guard = state.guard()?;
    let mut notes = state.store.load_notes()?;

    let existing = notes
        .iter_mut()
        .find(|item| item.id == note.id)
        .ok_or_else(|| format!("便签不存在: {}", note.id))?;

    let content_changed =
        existing.content_html != note.content_html || existing.color != note.color;

    note.updated_at = now_iso();
    *existing = note.clone();
    state.store.save_notes(&notes)?;

    let archived = if force_archive || content_changed {
        state.archive.save_snapshot(&note).ok()
    } else {
        None
    };
    Ok((note, archived))
}

#[tauri::command]
pub fn delete_note(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CmdResult<()> {
    {
        let _guard = state.guard()?;
        let mut notes = state.store.load_notes()?;
        let before = notes.len();
        notes.retain(|note| note.id != id);

        if notes.len() == before {
            return Err(format!("便签不存在: {id}"));
        }
        state.store.save_notes(&notes)?;

        // 归档过的便签软删除，仍可从历史窗口找回；从未归档的删除后不可恢复。
        let _ = state.archive.soft_delete(&id);
    }
    let _ = app.emit("archive-changed", ());
    Ok(())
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

/// 数据目录固定在 %APPDATA%\com.su96s.freednotes，与安装版本无关。
#[tauri::command]
pub fn get_data_dir(state: State<'_, AppState>) -> String {
    state.data_dir.to_string_lossy().to_string()
}

#[tauri::command]
pub fn open_data_dir(state: State<'_, AppState>) -> CmdResult<()> {
    let dir = &state.data_dir;
    std::fs::create_dir_all(dir).map_err(|e| format!("创建数据目录失败: {e}"))?;

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("打开数据目录失败: {e}"))?;
        Ok(())
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = dir;
        Err("仅支持 Windows".to_string())
    }
}

/// 把当前数据复制到 backups/freednotes-<时间>，方便手动迁移或留档。
#[tauri::command]
pub fn backup_data(state: State<'_, AppState>) -> CmdResult<String> {
    let _guard = state.guard()?;
    let dir = &state.data_dir;
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let mut backup_dir = dir.join("backups").join(format!("freednotes-{stamp}"));
    let mut suffix = 1;
    while backup_dir.exists() {
        backup_dir = dir
            .join("backups")
            .join(format!("freednotes-{stamp}-{suffix}"));
        suffix += 1;
    }
    std::fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("创建备份目录失败: {e}"))?;

    for name in ["notes.json", "settings.json"] {
        let source = dir.join(name);
        if source.exists() {
            std::fs::copy(&source, backup_dir.join(name))
                .map_err(|e| format!("备份 {name} 失败: {e}"))?;
        }
    }
    state.archive.backup_to(&backup_dir.join("archive.db"))?;

    Ok(backup_dir.to_string_lossy().to_string())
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

#[tauri::command]
pub fn save_note_to_archive(
    app: AppHandle,
    state: State<'_, AppState>,
    note: Note,
) -> CmdResult<ArchiveRecord> {
    // 先用前端传来的最新内容落盘并强制归档，避免读到尚未自动保存的旧快照。
    let (_, record) = save_note_inner(state.inner(), note, true)?;
    let record = record.ok_or_else(|| "空便签不能保存到历史".to_string())?;
    let _ = app.emit("archive-changed", ());
    Ok(record)
}

#[tauri::command]
pub fn list_archived_notes(
    state: State<'_, AppState>,
    query: Option<String>,
    include_deleted: Option<bool>,
) -> CmdResult<Vec<ArchiveRecord>> {
    state
        .archive
        .list(query.as_deref(), include_deleted.unwrap_or(false))
}

#[tauri::command]
pub fn delete_archived_note(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
) -> CmdResult<()> {
    state.archive.soft_delete(&id)?;
    let _ = app.emit("archive-changed", ());
    Ok(())
}

/// 用历史快照恢复便签并打开窗口。同 id 的活跃便签已存在时直接复用。
#[tauri::command]
pub async fn restore_archived_note(app: AppHandle, id: String) -> CmdResult<Note> {
    let note = {
        let state = app.state::<AppState>();
        restore_inner(&state, &id)?
    };
    open_note_window(&app, &note)?;
    let _ = app.emit("archive-changed", ());
    Ok(note)
}

fn restore_inner(state: &AppState, id: &str) -> CmdResult<Note> {
    let _guard = state.guard()?;
    let record = state
        .archive
        .get(id)?
        .ok_or_else(|| format!("历史记录不存在: {id}"))?;

    let mut notes = state.store.load_notes()?;
    let note = match notes.iter().find(|note| note.id == id) {
        Some(existing) => existing.clone(),
        None => {
            let note = Note::from_archive(
                record.note_id.clone(),
                record.content_html.clone(),
                record.color.clone(),
            );
            notes.push(note.clone());
            state.store.save_notes(&notes)?;
            note
        }
    };
    state.archive.clear_deleted(id)?;
    Ok(note)
}

/// 打开历史数据库窗口（单实例）。
#[tauri::command]
pub async fn open_history_window(app: AppHandle) -> CmdResult<()> {
    open_history_window_inner(&app)
}

fn open_history_window_inner(app: &AppHandle) -> CmdResult<()> {
    use tauri::{WebviewUrl, WebviewWindowBuilder};

    if let Some(existing) = app.get_webview_window("history") {
        let _ = existing.show();
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        return Ok(());
    }

    let en = app
        .state::<AppState>()
        .settings()
        .map(|settings| settings.language == "en")
        .unwrap_or(false);
    let (screen_w, screen_h) = primary_screen_size(app);
    let w = 760.0;
    let h = 720.0;
    let x = ((screen_w - w) / 2.0).max(0.0);
    let y = ((screen_h - h) / 2.0).max(0.0);

    WebviewWindowBuilder::new(
        app,
        "history",
        WebviewUrl::App("/index.html?view=history".into()),
    )
    .title(if en {
        "FreeDnotes · History"
    } else {
        "FreeDnotes · 历史数据库"
    })
    .inner_size(w, h)
    .position(x, y)
    .min_inner_size(560.0, 480.0)
    .focused(true)
    .build()
    .map_err(|e| format!("打开历史数据库失败: {e}"))?;

    Ok(())
}

pub(crate) fn create_note_and_open(app: &AppHandle) -> CmdResult<Note> {
    let note = {
        let state = app.state::<AppState>();
        create_note_inner(&state, None)?
    };
    open_note_window(app, &note)?;
    Ok(note)
}

/// 显示当前已打开且未关闭的便签窗口（包括隐藏/最小化的）。
/// 不会把数据库里未打开的历史便签全部弹出来；没有任何打开的便签时新建一张默认便签。
pub(crate) fn show_open_notes(app: &AppHandle) -> CmdResult<()> {
    let mut shown = false;

    for (label, window) in app.webview_windows() {
        if label == "main" || label.starts_with("note-") {
            let _ = window.unminimize();
            let _ = window.show();
            let _ = window.set_focus();
            shown = true;
        }
    }

    if !shown {
        return create_note_and_open(app).map(|_| ());
    }
    Ok(())
}

pub(crate) fn hide_all_notes(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label == "main" || label.starts_with("note-") {
            let _ = window.hide();
        }
    }
}

/// 主屏幕逻辑尺寸（CSS 像素）；拿不到显示器时退回 1920×1080。
fn primary_screen_size(app: &AppHandle) -> (f64, f64) {
    app.primary_monitor()
        .ok()
        .flatten()
        .map(|m| {
            let scale = m.scale_factor();
            let size = m.size();
            (size.width as f64 / scale, size.height as f64 / scale)
        })
        .unwrap_or((1920.0, 1080.0))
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
        let _ = existing.unminimize();
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(());
    }

    // 主屏幕尺寸 → 居中定位
    let (screen_w, screen_h) = primary_screen_size(app);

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

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_state() -> AppState {
        let dir = std::env::temp_dir().join(format!("freednotes-state-{}", uuid::Uuid::new_v4()));
        AppState::new(dir).unwrap()
    }

    #[test]
    fn save_note_archives_content_changes() {
        let state = temp_state();
        let mut note = Note::new("#FFF3B0".to_string());
        state.store.save_notes(&[note.clone()]).unwrap();

        note.content_html = "<p>自动归档的正文</p>".to_string();
        let (saved, archived) = save_note_inner(&state, note.clone(), false).unwrap();
        assert_eq!(saved.content_html, "<p>自动归档的正文</p>");
        assert!(archived.is_some());

        let record = state.archive.get(&note.id).unwrap().unwrap();
        assert!(record.plain_text.contains("自动归档的正文"));
        assert!(record.deleted_at.is_none());
    }

    #[test]
    fn save_note_geometry_does_not_refresh_archive() {
        let state = temp_state();
        let mut note = Note::new("#FFF3B0".to_string());
        state.store.save_notes(&[note.clone()]).unwrap();

        note.content_html = "<p>正文</p>".to_string();
        let (_, archived) = save_note_inner(&state, note.clone(), false).unwrap();
        assert!(archived.is_some());
        let first_saved_at = state.archive.get(&note.id).unwrap().unwrap().saved_at;

        // 只改变窗口位置/尺寸，不应刷新历史快照时间
        note.x = 120.0;
        note.y = 80.0;
        note.width = 640.0;
        let (_, archived) = save_note_inner(&state, note.clone(), false).unwrap();
        assert!(archived.is_none());
        let after = state.archive.get(&note.id).unwrap().unwrap();
        assert_eq!(after.saved_at, first_saved_at);
    }

    #[test]
    fn force_archive_on_empty_note_stays_out_of_history() {
        let state = temp_state();
        let note = Note::new("#FFF3B0".to_string());
        state.store.save_notes(&[note.clone()]).unwrap();

        let (_, archived) = save_note_inner(&state, note.clone(), true).unwrap();
        assert!(archived.is_none());
        assert!(state.archive.get(&note.id).unwrap().is_none());
    }

    #[test]
    fn restore_rebuilds_note_from_archive() {
        let state = temp_state();
        let mut note = Note::new("#FFF3B0".to_string());
        note.content_html = "<p>历史内容</p>".to_string();
        note.width = 480.0;

        state.store.save_notes(&[note.clone()]).unwrap();
        state.archive.save_snapshot(&note).unwrap();
        // 模拟删除活跃便签（归档软删除）
        state.store.save_notes(&[]).unwrap();
        state.archive.soft_delete(&note.id).unwrap();

        let restored = restore_inner(&state, &note.id).unwrap();
        assert_eq!(restored.id, note.id);
        assert_eq!(restored.content_html, "<p>历史内容</p>");
        // 窗口尺寸使用默认值，由打开逻辑负责居中
        assert_eq!(restored.width, 520.0);

        let notes = state.store.load_notes().unwrap();
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].id, note.id);

        let record = state.archive.get(&note.id).unwrap().unwrap();
        assert!(record.deleted_at.is_none());
    }

    #[test]
    fn restore_reuses_active_note() {
        let state = temp_state();
        let mut note = Note::new("#FFF3B0".to_string());
        note.content_html = "<p>归档时的内容</p>".to_string();
        state.store.save_notes(&[note.clone()]).unwrap();
        state.archive.save_snapshot(&note).unwrap();

        // 活跃便签在归档后继续编辑过：恢复时不应被旧快照覆盖
        note.content_html = "<p>更新后的内容</p>".to_string();
        state.store.save_notes(&[note.clone()]).unwrap();

        let restored = restore_inner(&state, &note.id).unwrap();
        assert_eq!(restored.content_html, "<p>更新后的内容</p>");
        assert_eq!(state.store.load_notes().unwrap().len(), 1);
    }

    #[test]
    fn restore_missing_record_fails() {
        let state = temp_state();
        assert!(restore_inner(&state, "not-exist").is_err());
    }
}
