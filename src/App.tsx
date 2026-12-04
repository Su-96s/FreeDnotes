import { useEffect, useState } from "react";
import "./App.css";
import { createNote, getNote, getSettings, listNotes } from "./lib/api";
import type { Note, Settings } from "./lib/types";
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

function App() {
  const [note, setNote] = useState<Note | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    (async () => {
      try {
        const s = await getSettings();
        setSettings(s);

        // 1. URL 指定了便签
        const urlId = readNoteId();
        if (urlId) {
          try {
            setNote(await getNote(urlId));
            return;
          } catch {
            // 便签不存在，继续走下面的逻辑
          }
        }

        // 2. 没有指定 id：打开最近编辑过的便签，而不是每次新建
        const notes = await listNotes();
        if (notes.length > 0) {
          const latest = [...notes].sort((a, b) =>
            b.updatedAt.localeCompare(a.updatedAt),
          )[0];
          setNote(await getNote(latest.id));
          syncNoteId(latest.id);
          return;
        }

        // 3. 一条都没有：新建
        const created = await createNote(s.defaultColor);
        setNote(created);
        syncNoteId(created.id);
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

export default App;
