import { invoke } from "@tauri-apps/api/core";

import type { Note, Settings } from "./types";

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
