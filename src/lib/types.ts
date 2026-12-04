export interface Note {
  id: string;
  contentHtml: string;
  color: string;
  radius: number;
  shadow: number;
  opacity: number;
  x: number;
  y: number;
  width: number;
  height: number;
  pinned: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface ArchiveRecord {
  noteId: string;
  contentHtml: string;
  plainText: string;
  color: string;
  savedAt: string;
  deletedAt: string | null;
}

export type Language = "zh-CN" | "en";

export interface Settings {
  autoLaunch: boolean;
  language: Language;
  defaultColor: string;
  customPalette: string[];
}
