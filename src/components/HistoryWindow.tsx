import { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";

import { translate, type I18nKey } from "../i18n";
import {
  deleteArchivedNote,
  getSettings,
  listArchivedNotes,
  restoreArchivedNote,
} from "../lib/api";
import type { ArchiveRecord, Language } from "../lib/types";

export default function HistoryWindow() {
  const [language, setLanguage] = useState<Language>("zh-CN");
  const [records, setRecords] = useState<ArchiveRecord[]>([]);
  const [query, setQuery] = useState("");
  const [debouncedQuery, setDebouncedQuery] = useState("");
  const [includeDeleted, setIncludeDeleted] = useState(false);
  const [activeColor, setActiveColor] = useState<string | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [expanded, setExpanded] = useState<Set<string>>(new Set());
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const tr = (key: I18nKey) => translate(language, key);

  useEffect(() => {
    getSettings()
      .then((settings) => setLanguage(settings.language))
      .catch(() => {});
  }, []);

  // 搜索输入防抖，避免每次按键都查库
  useEffect(() => {
    const timer = window.setTimeout(() => setDebouncedQuery(query), 250);
    return () => window.clearTimeout(timer);
  }, [query]);

  const load = useCallback(async () => {
    try {
      const list = await listArchivedNotes(debouncedQuery, includeDeleted);
      setRecords(list);
      setError(null);
      setSelected((prev) => {
        const next = new Set(
          [...prev].filter((id) => list.some((record) => record.noteId === id)),
        );
        return next.size === prev.size && [...next].every((id) => prev.has(id))
          ? prev
          : next;
      });
    } catch (err) {
      console.error("加载历史记录失败:", err);
      setError(tr("historyLoadFailed"));
    } finally {
      setLoading(false);
    }
  }, [debouncedQuery, includeDeleted]);

  useEffect(() => {
    load();
  }, [load]);

  // 便签被归档 / 删除 / 恢复时自动刷新
  useEffect(() => {
    let dispose: (() => void) | undefined;
    listen("archive-changed", () => {
      load();
    }).then((unlisten) => {
      dispose = unlisten;
    });
    return () => dispose?.();
  }, [load]);

  const colors = useMemo(
    () => [...new Set(records.map((record) => record.color))],
    [records],
  );

  const visible = useMemo(
    () =>
      activeColor
        ? records.filter((record) => record.color === activeColor)
        : records,
    [records, activeColor],
  );

  const toggleSelected = (noteId: string) => {
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(noteId)) {
        next.delete(noteId);
      } else {
        next.add(noteId);
      }
      return next;
    });
  };

  const toggleExpanded = (noteId: string) => {
    setExpanded((prev) => {
      const next = new Set(prev);
      if (next.has(noteId)) {
        next.delete(noteId);
      } else {
        next.add(noteId);
      }
      return next;
    });
  };

  // 展开/收起整条记录；正在选择正文时不打断用户
  const handleRowClick = (noteId: string) => {
    const selection = window.getSelection();
    if (selection && !selection.isCollapsed) return;
    toggleExpanded(noteId);
  };

  const handleRestore = async (noteId: string) => {
    try {
      await restoreArchivedNote(noteId);
    } catch (err) {
      console.error("恢复便签失败:", err);
      setError(tr("historyActionFailed"));
    }
  };

  const handleDelete = async (noteId: string) => {
    try {
      await deleteArchivedNote(noteId);
    } catch (err) {
      console.error("删除历史记录失败:", err);
      setError(tr("historyActionFailed"));
    }
  };

  const handleBatchRestore = async () => {
    const ids = [...selected];
    setSelected(new Set());
    try {
      for (const id of ids) {
        await restoreArchivedNote(id);
      }
    } catch (err) {
      console.error("批量恢复失败:", err);
      setError(tr("historyActionFailed"));
    }
  };

  const handleBatchDelete = async () => {
    const ids = [...selected].filter((id) => {
      const record = records.find((item) => item.noteId === id);
      return record && !record.deletedAt;
    });
    setSelected(new Set());
    try {
      for (const id of ids) {
        await deleteArchivedNote(id);
      }
    } catch (err) {
      console.error("批量删除失败:", err);
      setError(tr("historyActionFailed"));
    }
  };

  const formatTime = (iso: string) => {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return iso;
    return date.toLocaleString(language === "en" ? "en-US" : "zh-CN", {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  };

  return (
    <div className="history-shell">
      <header className="history-header">
        <div>
          <h1>{tr("historyTitle")}</h1>
          <p className="history-subtitle">
            {records.length} {tr("historyCountUnit")}
          </p>
        </div>
      </header>

      <div className="history-toolbar">
        <input
          className="history-search"
          type="search"
          autoFocus
          placeholder={tr("historySearch")}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <label className="history-toggle">
          <input
            type="checkbox"
            checked={includeDeleted}
            onChange={(e) => setIncludeDeleted(e.target.checked)}
          />
          <span>{tr("historyIncludeDeleted")}</span>
        </label>
      </div>

      {colors.length > 0 && (
        <div className="history-colors">
          <button
            className={`history-color all${activeColor === null ? " active" : ""}`}
            onClick={() => setActiveColor(null)}
          >
            {tr("historyAllColors")}
          </button>
          {colors.map((color) => (
            <button
              key={color}
              className={`history-color${activeColor === color ? " active" : ""}`}
              style={{ background: color }}
              title={color}
              onClick={() =>
                setActiveColor((prev) => (prev === color ? null : color))
              }
            />
          ))}
        </div>
      )}

      {selected.size > 0 && (
        <div className="history-batch">
          <span>
            {tr("historySelected")} {selected.size}
          </span>
          <div className="history-batch-actions">
            <button onClick={handleBatchRestore}>
              {tr("historyBatchRestore")}
            </button>
            <button className="danger" onClick={handleBatchDelete}>
              {tr("historyBatchDelete")}
            </button>
          </div>
        </div>
      )}

      {error && <div className="history-error">{error}</div>}

      <div className="history-list-wrap">
        {loading ? (
          <div className="history-empty">{tr("historyLoading")}</div>
        ) : visible.length === 0 ? (
          <div className="history-empty">
            <strong>{tr("historyEmpty")}</strong>
            <span>{tr("historyEmptyHint")}</span>
          </div>
        ) : (
          <ul className="history-list">
            {visible.map((record) => {
              const isExpanded = expanded.has(record.noteId);
              return (
                <li
                  key={record.noteId}
                  className={`history-item${
                    record.deletedAt ? " deleted" : ""
                  }${selected.has(record.noteId) ? " selected" : ""}${
                    isExpanded ? " expanded" : ""
                  }`}
                  onClick={() => handleRowClick(record.noteId)}
                >
                  <input
                    className="history-item-check"
                    type="checkbox"
                    checked={selected.has(record.noteId)}
                    onChange={() => toggleSelected(record.noteId)}
                    onClick={(e) => e.stopPropagation()}
                  />
                  <span
                    className="history-dot"
                    style={{ background: record.color }}
                  />
                  <div className="history-main">
                    {isExpanded ? (
                      record.contentHtml ? (
                        <div
                          className="history-content"
                          dangerouslySetInnerHTML={{
                            __html: record.contentHtml,
                          }}
                        />
                      ) : (
                        <p className="history-content">
                          {record.plainText}
                        </p>
                      )
                    ) : (
                      <p className="history-preview">{record.plainText}</p>
                    )}
                    <div className="history-meta">
                      <span>{formatTime(record.savedAt)}</span>
                      {record.deletedAt && (
                        <span className="history-deleted-tag">
                          {tr("historyDeleted")}
                        </span>
                      )}
                    </div>
                  </div>
                  <span
                    className={`history-chevron${isExpanded ? " open" : ""}`}
                    aria-hidden="true"
                  >
                    <svg viewBox="0 0 16 16" width="14" height="14">
                      <path
                        d="M6 4l4 4-4 4"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="1.6"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                      />
                    </svg>
                  </span>
                  <div className="history-actions">
                    <button
                      onClick={(e) => {
                        e.stopPropagation();
                        handleRestore(record.noteId);
                      }}
                    >
                      {tr("historyRestore")}
                    </button>
                    {!record.deletedAt && (
                      <button
                        className="danger"
                        onClick={(e) => {
                          e.stopPropagation();
                          handleDelete(record.noteId);
                        }}
                      >
                        {tr("historyDelete")}
                      </button>
                    )}
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </div>
    </div>
  );
}
