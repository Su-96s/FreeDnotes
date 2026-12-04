import { useEffect, useState } from "react";
import { getNote, createNote, getSettings } from "./lib/api";
import type { Note, Settings } from "./lib/types";
import NoteWindow from "./components/NoteWindow";

/** 从 URL query 中取 ?noteId=xxx */
function readNoteId(): string | null {
  const params = new URLSearchParams(window.location.search);
  return params.get("noteId");
}

function App() {
  const [note, setNote] = useState<Note | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    (async () => {
      try {
        const s = await getSettings();
        setSettings(s);

        let id = readNoteId();
        if (id) {
          try {
            setNote(await getNote(id));
            return;
          } catch {
            // 指定 id 不存在，回退到创建新便签
          }
        }
        // 没有 id 或找不到 → 创建新便签并通过 URL 同步 id（便于后续刷新）
        const n = await createNote(s.defaultColor);
        setNote(n);
        const url = new URL(window.location.href);
        url.searchParams.set("noteId", n.id);
        window.history.replaceState({}, "", url.toString());
      } catch (err) {
        setError(err instanceof Error ? err.message : String(err));
      }
    })();
  }, []);

  if (error) {
    return (
      <div className="boot-error">
        <p>加载便签失败：{error}</p>
      </div>
    );
  }

  if (!note || !settings) {
    return null;
  }

  return <NoteWindow initial={note} settings={settings} />;
}

export default App;
