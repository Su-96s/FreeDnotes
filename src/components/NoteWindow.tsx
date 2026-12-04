import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type MouseEvent as ReactMouseEvent,
} from "react";

import AppSettings from "./AppSettings";
import NoteSettings from "./NoteSettings";
import TiptapEditor from "./TiptapEditor";
import { translate, type I18nKey } from "../i18n";
import { useDebouncedSave } from "../hooks/useDebouncedSave";
import {
  createNoteWindow,
  deleteNote,
  openHistoryWindow,
  saveNote,
  saveNoteToArchive,
} from "../lib/api";
import type { Editor } from "@tiptap/react";
import type { Note, Settings } from "../lib/types";

type ResizeDir =
  | "North"
  | "South"
  | "East"
  | "West"
  | "NorthEast"
  | "NorthWest"
  | "SouthEast"
  | "SouthWest";

const RESIZE_HANDLES: { dir: ResizeDir; className: string }[] = [
  { dir: "North", className: "rh-n" },
  { dir: "South", className: "rh-s" },
  { dir: "West", className: "rh-w" },
  { dir: "East", className: "rh-e" },
  { dir: "NorthWest", className: "rh-nw" },
  { dir: "NorthEast", className: "rh-ne" },
  { dir: "SouthWest", className: "rh-sw" },
  { dir: "SouthEast", className: "rh-se" },
];

interface Props {
  initial: Note;
  settings: Settings;
}

export default function NoteWindow({ initial, settings }: Props) {
  const [note, setNote] = useState<Note>(initial);
  const [editor, setEditor] = useState<Editor | null>(null);
  const [showMore, setShowMore] = useState(false);
  const [showStyle, setShowStyle] = useState(false);
  const [showAppSettings, setShowAppSettings] = useState(false);
  const [appSettings, setAppSettings] = useState<Settings>(settings);
  const [dirty, setDirty] = useState(false);
  const [active, setActive] = useState(true);
  const [notice, setNotice] = useState<string | null>(null);
  const noticeTimerRef = useRef<number | undefined>(undefined);
  const noteRef = useRef(note);
  noteRef.current = note;
  const editorRef = useRef<Editor | null>(null);
  editorRef.current = editor;
  const lastColorPickRef = useRef(0);

  // 窗口失焦：收起菜单、隐藏悬浮条，必要时关闭样式面板
  const handleWindowBlur = useCallback(() => {
    setActive(false);
    setShowMore(false);
    setShowAppSettings(false);
    editorRef.current?.commands.blur();
    if (Date.now() - lastColorPickRef.current > 4000) {
      setShowStyle(false);
    }
  }, []);

  // 防抖自动保存
  useDebouncedSave(
    note,
    async (n) => {
      try {
        await saveNote(n);
        setDirty(false);
      } catch (err) {
        console.error("保存失败:", err);
      }
    },
    500,
  );

  // 窗口获得/失去焦点：控制菜单栏显示或自动隐藏
  useEffect(() => {
    const win = getCurrentWindow();
    const unlisten = win.onFocusChanged(({ payload: focused }) => {
      if (focused) {
        setActive(true);
      } else {
        handleWindowBlur();
      }
    });
    return () => {
      unlisten.then((f) => f());
    };
  }, [handleWindowBlur]);

  // 浏览器层面的兜底：点击到其他应用时同样收起所有浮层
  useEffect(() => {
    window.addEventListener("blur", handleWindowBlur);
    return () => window.removeEventListener("blur", handleWindowBlur);
  }, [handleWindowBlur]);

  // 置顶状态 → 同步到窗口
  useEffect(() => {
    getCurrentWindow()
      .setAlwaysOnTop(note.pinned)
      .catch(() => {});
  }, [note.pinned]);

  // Esc 关闭菜单/样式浮层
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setShowMore(false);
        setShowStyle(false);
        setShowAppSettings(false);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  // Ctrl+S 立即保存
  useEffect(() => {
    const onKeyDown = async (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== "s") return;
      e.preventDefault();
      try {
        await saveNote(noteRef.current);
        setDirty(false);
      } catch (err) {
        console.error("保存失败:", err);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  // 关闭窗口 = 隐藏到托盘；空便签直接删除
  useEffect(() => {
    const win = getCurrentWindow();
    let unlisten: (() => void) | undefined;

    win
      .onCloseRequested(async () => {
        const html = noteRef.current.contentHtml;
        const isEmpty = !html || html.replace(/<[^>]+>/g, "").trim() === "";
        if (isEmpty) {
          try {
            await deleteNote(noteRef.current.id);
          } catch (err) {
            console.warn("删除空便签失败:", err);
          }
          await win.destroy().catch(() => {});
        }
      })
      .then((fn) => {
        unlisten = fn;
      });

    return () => {
      unlisten?.();
    };
  }, []);

  const handleClose = async () => {
    const win = getCurrentWindow();
    const html = noteRef.current.contentHtml;
    const isEmpty = !html || html.replace(/<[^>]+>/g, "").trim() === "";

    try {
      if (isEmpty) {
        await deleteNote(noteRef.current.id);
        await win.destroy();
      } else {
        await win.hide();
      }
    } catch (err) {
      console.error("关闭便签失败:", err);
    }
  };

  // 记录窗口位置和尺寸，供下次打开时恢复
  useEffect(() => {
    const win = getCurrentWindow();
    let timer: number | undefined;
    let disposed = false;

    const schedule = () => {
      if (disposed) return;
      if (timer) window.clearTimeout(timer);
      timer = window.setTimeout(async () => {
        try {
          const [pos, size, scale] = await Promise.all([
            win.outerPosition(),
            win.innerSize(),
            win.scaleFactor(),
          ]);
          if (disposed) return;
          setNote((prev) => ({
            ...prev,
            x: pos.x / scale,
            y: pos.y / scale,
            width: size.width / scale,
            height: size.height / scale,
          }));
        } catch (err) {
          console.warn("保存窗口位置失败:", err);
        }
      }, 400);
    };

    const unlistenMove = win.onMoved(schedule);
    const unlistenResize = win.onResized(schedule);

    return () => {
      disposed = true;
      if (timer) window.clearTimeout(timer);
      unlistenMove.then((fn) => fn());
      unlistenResize.then((fn) => fn());
    };
  }, []);

  const updateNote = (patch: Partial<Note>) => {
    setNote((prev) => ({ ...prev, ...patch }));
    setDirty(true);
  };

  const tr = (key: I18nKey) => translate(appSettings.language, key);

  const handleCreateNew = async () => {
    try {
      await createNoteWindow(appSettings.defaultColor);
    } catch (err) {
      console.error("创建新便签失败:", err);
    }
  };

  const showNotice = (text: string) => {
    setNotice(text);
    if (noticeTimerRef.current) window.clearTimeout(noticeTimerRef.current);
    noticeTimerRef.current = window.setTimeout(() => setNotice(null), 2000);
  };

  useEffect(
    () => () => {
      if (noticeTimerRef.current) window.clearTimeout(noticeTimerRef.current);
    },
    [],
  );

  const handleSaveToHistory = async () => {
    setShowMore(false);
    try {
      await saveNoteToArchive(noteRef.current.id);
      showNotice(tr("savedToHistory"));
    } catch (err) {
      console.error("保存到历史失败:", err);
      showNotice(tr("saveHistoryFailed"));
    }
  };

  const handleOpenHistory = async () => {
    setShowMore(false);
    try {
      await openHistoryWindow();
    } catch (err) {
      console.error("打开历史数据库失败:", err);
    }
  };

  const noteStyle: CSSProperties = {
    background: hexWithAlpha(note.color, note.opacity),
    borderRadius: `${note.radius}px`,
    boxShadow: shadowFor(note.shadow),
  };

  const handleHeaderMouseDown = (e: ReactMouseEvent<HTMLElement>) => {
    if ((e.target as HTMLElement).closest("button")) return;
    e.preventDefault();
    getCurrentWindow().startDragging().catch(() => {});
  };

  const startResize =
    (dir: ResizeDir) => (e: ReactMouseEvent<HTMLElement>) => {
      e.preventDefault();
      e.stopPropagation();
      getCurrentWindow().startResizeDragging(dir).catch(() => {});
    };

  return (
    <div
      className="window-shell"
      onMouseDown={() => {
        if (!active) setActive(true);
      }}
    >
      {RESIZE_HANDLES.map(({ dir, className }) => (
        <div
          key={dir}
          className={`resize-handle ${className}`}
          onMouseDown={startResize(dir)}
        />
      ))}

      <div
        className={`note-window${active ? "" : " idle"}`}
        style={noteStyle}
      >
        <header className="note-header" onMouseDown={handleHeaderMouseDown}>
          <button
            className="new-note"
            title={tr("newNote")}
            onMouseDown={(e) => e.stopPropagation()}
            onClick={handleCreateNew}
          >
            ＋ {tr("newNote")}
          </button>
          <div
            className="note-header-actions"
            onMouseDown={(e) => e.stopPropagation()}
          >
            <button
              className={`na-btn pin${note.pinned ? " active" : ""}`}
              title={note.pinned ? tr("unpin") : tr("pin")}
              onClick={() => updateNote({ pinned: !note.pinned })}
            >
              <svg
                viewBox="0 0 24 24"
                width="16"
                height="16"
                fill="currentColor"
                aria-hidden="true"
              >
                <path d="M16 9V4h1c.55 0 1-.45 1-1s-.45-1-1-1H7c-.55 0-1 .45-1 1s.45 1 1 1h1v5c0 1.66-1.34 3-3 3v2h5.97v7l1 1 1-1v-7H19v-2c-1.66 0-3-1.34-3-3z" />
              </svg>
            </button>
            <button
              className={`na-btn more${showMore ? " active" : ""}`}
              title={tr("more")}
              onClick={() => {
                setShowMore((v) => !v);
                setShowStyle(false);
                setShowAppSettings(false);
              }}
            >
              ⋯
            </button>
            <button
              className="na-btn close"
              title={tr("closeNote")}
              onClick={handleClose}
            >
              ✕
            </button>
          </div>
        </header>

        <main
          className="note-body"
          onMouseDown={() => editor?.chain().focus().run()}
        >
          <TiptapEditor
            contentHtml={note.contentHtml}
            language={appSettings.language}
            onChange={(html) => updateNote({ contentHtml: html })}
            editorRef={setEditor}
          />
        </main>

        <footer className="note-footer">
          <div className="footer-actions">
            <button
              className="foot-btn"
              title={tr("undo")}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => editor?.chain().focus().undo().run()}
            >
              ↶
            </button>
            <button
              className="foot-btn"
              title={tr("redo")}
              onMouseDown={(e) => e.preventDefault()}
              onClick={() => editor?.chain().focus().redo().run()}
            >
              ↷
            </button>
          </div>
          <div className="footer-status">
            {dirty && (
              <span className="save-indicator saving" title={tr("saveNow")}>
                {tr("saving")}
              </span>
            )}
            {notice && <span className="save-indicator notice">{notice}</span>}
          </div>
        </footer>

        {showMore && (
          <>
            <div
              className="menu-backdrop"
              onClick={() => setShowMore(false)}
            />
            <div className="more-menu">
              <button
                className="menu-item"
                onClick={() => {
                  setShowMore(false);
                  setShowAppSettings(false);
                  setShowStyle(true);
                }}
              >
                {tr("style")}
              </button>
              <button
                className="menu-item"
                onClick={() => {
                  setShowMore(false);
                  setShowStyle(false);
                  setShowAppSettings(true);
                }}
              >
                {tr("settings")}
              </button>
              <button className="menu-item" onClick={handleSaveToHistory}>
                {tr("saveToHistory")}
              </button>
              <button className="menu-item" onClick={handleOpenHistory}>
                {tr("history")}
              </button>
            </div>
          </>
        )}

        {showStyle && (
          <>
            <div
              className="menu-backdrop"
              onClick={() => setShowStyle(false)}
            />
            <NoteSettings
              note={note}
              settings={appSettings}
              language={appSettings.language}
              onChange={updateNote}
              onClose={() => setShowStyle(false)}
              onColorPickerOpened={() => {
                lastColorPickRef.current = Date.now();
              }}
            />
          </>
        )}

        {showAppSettings && (
          <>
            <div
              className="menu-backdrop"
              onClick={() => setShowAppSettings(false)}
            />
            <AppSettings
              settings={appSettings}
              onSettingsChange={setAppSettings}
              onClose={() => setShowAppSettings(false)}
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
