import { invoke } from "@tauri-apps/api/core";

import type { ArchiveRecord, Note, Settings } from "./types";

export const listNotes = () => invoke<Note[]>("list_notes");

export const getNote = (id: string) => invoke<Note>("get_note", { id });

export const createNote = (color?: string | null) =>
  invoke<Note>("create_note", { color });

export const createNoteWindow = (color?: string | null) =>
  invoke<Note>("create_note_window", { color });

export const saveNote = (note: Note) => invoke<Note>("save_note", { note });

export const deleteNote = (id: string) => invoke<void>("delete_note", { id });

export const getSettings = () => invoke<Settings>("get_settings");

export const saveSettings = (settings: Settings) =>
  invoke<Settings>("save_settings", { settings });

export const setMainNote = (id: string) =>
  invoke<void>("set_main_note", { id });

export const saveNoteToArchive = (note: Note) =>
  invoke<ArchiveRecord>("save_note_to_archive", { note });

export const listArchivedNotes = (query?: string | null, includeDeleted = false) =>
  invoke<ArchiveRecord[]>("list_archived_notes", { query, includeDeleted });

export const deleteArchivedNote = (id: string) =>
  invoke<void>("delete_archived_note", { id });

export const restoreArchivedNote = (id: string) =>
  invoke<Note>("restore_archived_note", { id });

export const openHistoryWindow = () => invoke<void>("open_history_window");

export const getDataDir = () => invoke<string>("get_data_dir");

export const openDataDir = () => invoke<void>("open_data_dir");

export const backupData = () => invoke<string>("backup_data");
