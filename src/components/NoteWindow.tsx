import { useEffect, useRef, useState, type CSSProperties } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";

import NoteToolbar from "./NoteToolbar";
import NoteSettings from "./NoteSettings";
import TiptapEditor from "./TiptapEditor";
import { useDebouncedSave } from "../hooks/useDebouncedSave";
import { createNoteWindow, deleteNote, saveNote } from "../lib/api";
import type { Editor } from "@tiptap/react";
import type { Note, Settings } from "../lib/types";

interface Props {
  initial: Note;
  settings: Settings;
}

export default function NoteWindow({ initial, settings }: Props) {
  const [note, setNote] = useState<Note>(initial);
  const [editor, setEditor] = useState<Editor | null>(null);
  const [showSettings, setShowSettings] = useState(false);
  const [dirty, setDirty] = useState(false);
  const savedRef = useRef(true);

  // 防抖自动保存
  useDebouncedSave(
    note,
    async (n) => {
      savedRef.current = false;
      try {
        await saveNote(n);
        savedRef.current = true;
        setDirty(false);
      } catch (err) {
        console.error("保存失败:", err);
      }
    },
    500,
  );

  // 置顶状态 → 同步到窗口
  useEffect(() => {
    getCurrentWindow()
      .setAlwaysOnTop(note.pinned)
      .catch(() => {});
  }, [note.pinned]);

  // Esc 关闭设置浮层
  useEffect(() => {
    if (!showSettings) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") setShowSettings(false);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [showSettings]);

  // 关闭窗口时：空便签直接删除且不归档
  useEffect(() => {
    const win = getCurrentWindow();
    const setup = async () => {
      await win.once("tauri://close-requested", async () => {
        const isEmpty =
          !note.contentHtml ||
          note.contentHtml.replace(/<[^>]+>/g, "").trim() === "";
        if (isEmpty) {
          try {
            await deleteNote(note.id);
          } catch (err) {
            console.warn("删除空便签失败:", err);
          }
        }
        win.destroy().catch(() => {});
      });
    };
    setup();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [note.id]);

  const updateNote = (patch: Partial<Note>) => {
    setNote((prev) => ({ ...prev, ...patch }));
    setDirty(true);
  };

  const handleCreateNew = async () => {
    try {
      await createNoteWindow(settings.defaultColor);
    } catch (err) {
      console.error("创建新便签失败:", err);
    }
  };

  const noteStyle: CSSProperties = {
    background: hexWithAlpha(note.color, note.opacity),
    borderRadius: `${note.radius}px`,
    boxShadow: shadowFor(note.shadow),
  };

  return (
    <div className="window-shell">
      <div className="note-window" style={noteStyle}>
        <header className="note-header" data-tauri-drag-region>
          <div className="note-drag" data-tauri-drag-region>
            <span className="note-dot" />
          </div>
          <div
            className="note-header-actions"
            onMouseDown={(e) => e.stopPropagation()}
          >
            <button className="na-btn" title="新建便签" onClick={handleCreateNew}>
              ＋
            </button>
            <button
              className={`na-btn${note.pinned ? " active" : ""}`}
              title={note.pinned ? "取消置顶" : "置顶"}
              onClick={() => updateNote({ pinned: !note.pinned })}
            >
              📌
            </button>
            <button
              className={`na-btn${showSettings ? " active" : ""}`}
              title="外观设置"
              onClick={() => setShowSettings((v) => !v)}
            >
              ⚙
            </button>
            <button
              className="na-btn close"
              title="关闭便签"
              onClick={() => getCurrentWindow().close()}
            >
              ✕
            </button>
          </div>
        </header>

        {editor && <NoteToolbar editor={editor} />}

        <main
          className="note-body"
          onMouseDown={() => editor?.chain().focus().run()}
        >
          <TiptapEditor
            contentHtml={note.contentHtml}
            onChange={(html) => updateNote({ contentHtml: html })}
            editorRef={setEditor}
          />
        </main>

        <footer className="note-footer">
          <span className={`save-indicator${dirty ? " saving" : " saved"}`}>
            {dirty ? "保存中…" : savedRef.current ? "已保存" : "保存中…"}
          </span>
        </footer>

        {showSettings && (
          <>
            <div
              className="settings-backdrop"
              onClick={() => setShowSettings(false)}
            />
            <NoteSettings
              note={note}
              settings={settings}
              onChange={updateNote}
              onClose={() => setShowSettings(false)}
            />
          </>
        )}
      </div>
    </div>
  );
}

function hexWithAlpha(hex: string, alpha: number): string {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex);
  if (!m) return hex;
  const r = parseInt(m[1].slice(0, 2), 16);
  const g = parseInt(m[1].slice(2, 4), 16);
  const b = parseInt(m[1].slice(4, 6), 16);
  return `rgba(${r}, ${g}, ${b}, ${alpha})`;
}

function shadowFor(strength: number): string {
  const blur = Math.round(8 + 16 * strength);
  const spread = Math.round(2 + 3 * strength);
  const op = 0.05 + 0.15 * strength;
  return `0 ${spread}px ${blur}px rgba(0,0,0,${op.toFixed(3)})`;
}
