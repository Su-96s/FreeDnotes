use std::path::PathBuf;
use std::sync::Mutex;

use tauri::State;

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
