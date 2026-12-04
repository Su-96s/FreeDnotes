import { useEffect, useState } from "react";
import {
  currentMonitor,
  getCurrentWindow,
  LogicalPosition,
} from "@tauri-apps/api/window";

import "./App.css";
import { createNote, getNote, getSettings, listNotes, setMainNote } from "./lib/api";
import type { Note, Settings } from "./lib/types";
import HistoryWindow from "./components/HistoryWindow";
import NoteWindow from "./components/NoteWindow";

/** 从 URL query 中取 ?noteId=xxx */
function readNoteId(): string | null {
  const params = new URLSearchParams(window.location.search);
  return params.get("noteId");
}

function syncNoteId(id: string) {
  const url = new URL(window.location.href);
  url.searchParams.set("noteId", id);
  window.history.replaceState({}, "", url.toString());
}

function NoteApp() {
  const [note, setNote] = useState<Note | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const applyNote = async (loaded: Note) => {
      setNote(loaded);
      syncNoteId(loaded.id);

      const win = getCurrentWindow();
      if (win.label !== "main") return;

      try {
        // 让托盘知道主窗口当前展示的是哪张便签
        await setMainNote(loaded.id);

        // 主窗口固定使用默认尺寸启动，只恢复上次位置
        const monitor = await currentMonitor();
        if (monitor) {
          const scale = await win.scaleFactor();
          const screenW = monitor.size.width / scale;
          const screenH = monitor.size.height / scale;

          if (
            (loaded.x !== 0 || loaded.y !== 0) &&
            loaded.x >= 0 &&
            loaded.y >= 0 &&
            loaded.x < screenW - 80 &&
            loaded.y < screenH - 80
          ) {
            await win.setPosition(new LogicalPosition(loaded.x, loaded.y));
          }
        }
      } catch (err) {
        console.warn("恢复主便签位置失败:", err);
      }
    };

    (async () => {
      try {
        const s = await getSettings();
        setSettings(s);

        // 1. URL 指定了便签
        const urlId = readNoteId();
        if (urlId) {
          try {
            await applyNote(await getNote(urlId));
            return;
          } catch {
            // 便签不存在，继续走下面的逻辑
          }
        }

        // 2. 打开最近编辑过的便签，而不是每次新建
        const notes = await listNotes();
        if (notes.length > 0) {
          const latest = [...notes].sort((a, b) =>
            b.updatedAt.localeCompare(a.updatedAt),
          )[0];
          await applyNote(await getNote(latest.id));
          return;
        }

        // 3. 一条都没有：新建
        await applyNote(await createNote(s.defaultColor));
      } catch (err) {
        setError(err instanceof Error ? err.message : String(err));
      }
    })();
  }, []);

  if (error) {
    return (
      <div className="window-shell">
        <div className="boot-error">
          <p>加载便签失败：{error}</p>
        </div>
      </div>
    );
  }

  if (!note || !settings) {
    return null;
  }

  return <NoteWindow initial={note} settings={settings} />;
}

/** 历史窗口复用同一个入口：?view=history 时渲染管理界面。 */
function App() {
  const history = new URLSearchParams(window.location.search).get("view");
  return history === "history" ? <HistoryWindow /> : <NoteApp />;
}

export default App;
