use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use rusqlite::types::Value;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::models::{now_iso, Note};

/// 历史库中的一条便签快照。手动“保存到历史”时写入，删除活跃便签时软删除。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveRecord {
    pub note_id: String,
    pub content_html: String,
    pub plain_text: String,
    pub color: String,
    pub saved_at: String,
    pub deleted_at: Option<String>,
}

pub struct Archive {
    conn: Mutex<Connection>,
}

impl Archive {
    pub fn new(dir: PathBuf) -> Result<Self, String> {
        std::fs::create_dir_all(&dir).map_err(|e| format!("创建数据目录失败: {e}"))?;
        let conn = Connection::open(dir.join("archive.db"))
            .map_err(|e| format!("打开历史数据库失败: {e}"))?;

        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
            .map_err(|e| format!("启用 WAL 失败: {e}"))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS archived_notes (
                note_id      TEXT PRIMARY KEY,
                content_html TEXT NOT NULL,
                plain_text   TEXT NOT NULL,
                color        TEXT NOT NULL,
                saved_at     TEXT NOT NULL,
                deleted_at   TEXT
            );
            CREATE INDEX IF NOT EXISTS idx_archived_saved_at ON archived_notes(saved_at DESC);
            CREATE INDEX IF NOT EXISTS idx_archived_color ON archived_notes(color);
            PRAGMA user_version = 1;",
        )
        .map_err(|e| format!("初始化历史数据库失败: {e}"))?;

        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, String> {
        self.conn.lock().map_err(|e| e.to_string())
    }

    /// 把 WAL 日志合并回主数据库文件，退出或备份前调用。
    pub fn checkpoint(&self) -> Result<(), String> {
        let conn = self.lock()?;
        conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .map_err(|e| format!("合并历史数据库失败: {e}"))?;
        Ok(())
    }

    /// 用 VACUUM INTO 导出一致的数据库副本（包含 WAL 中尚未合并的数据）。
    pub fn backup_to(&self, dest: &std::path::Path) -> Result<(), String> {
        let conn = self.lock()?;
        let path = dest.to_string_lossy().replace('\'', "''");
        conn.execute_batch(&format!("VACUUM INTO '{path}'"))
            .map_err(|e| format!("备份历史数据库失败: {e}"))?;
        Ok(())
    }

    /// 以 noteId 为键 upsert 快照；重复保存覆盖旧快照并刷新 savedAt。
    pub fn save_snapshot(&self, note: &Note) -> Result<ArchiveRecord, String> {
        let plain_text = html_to_text(&note.content_html);
        if plain_text.trim().is_empty() {
            return Err("空便签不能保存到历史".to_string());
        }

        let now = now_iso();
        {
            let conn = self.lock()?;
            conn.execute(
                "INSERT INTO archived_notes
                    (note_id, content_html, plain_text, color, saved_at, deleted_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, NULL)
                 ON CONFLICT(note_id) DO UPDATE SET
                    content_html = excluded.content_html,
                    plain_text   = excluded.plain_text,
                    color        = excluded.color,
                    saved_at     = excluded.saved_at,
                    deleted_at   = NULL",
                params![note.id, note.content_html, plain_text, note.color, now],
            )
            .map_err(|e| format!("写入历史数据库失败: {e}"))?;
        }

        Ok(ArchiveRecord {
            note_id: note.id.clone(),
            content_html: note.content_html.clone(),
            plain_text,
            color: note.color.clone(),
            saved_at: now,
            deleted_at: None,
        })
    }

    /// 按保存时间倒序列出快照；query 为关键词，include_deleted 控制是否包含软删除项。
    pub fn list(
        &self,
        query: Option<&str>,
        include_deleted: bool,
    ) -> Result<Vec<ArchiveRecord>, String> {
        let mut sql = String::from(
            "SELECT note_id, content_html, plain_text, color, saved_at, deleted_at
             FROM archived_notes WHERE 1 = 1",
        );
        let mut values: Vec<Value> = Vec::new();

        if let Some(query) = query.map(str::trim).filter(|q| !q.is_empty()) {
            sql.push_str(" AND plain_text LIKE ? ESCAPE '\\'");
            values.push(Value::Text(format!("%{}%", escape_like(query))));
        }
        if !include_deleted {
            sql.push_str(" AND deleted_at IS NULL");
        }
        sql.push_str(" ORDER BY saved_at DESC");

        let conn = self.lock()?;
        let mut stmt = conn
            .prepare(&sql)
            .map_err(|e| format!("查询历史数据库失败: {e}"))?;
        let rows = stmt
            .query_map(rusqlite::params_from_iter(values), row_to_record)
            .map_err(|e| format!("查询历史数据库失败: {e}"))?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("读取历史记录失败: {e}"))
    }

    pub fn get(&self, note_id: &str) -> Result<Option<ArchiveRecord>, String> {
        let conn = self.lock()?;
        conn.query_row(
            "SELECT note_id, content_html, plain_text, color, saved_at, deleted_at
             FROM archived_notes WHERE note_id = ?1",
            params![note_id],
            row_to_record,
        )
        .optional()
        .map_err(|e| format!("读取历史记录失败: {e}"))
    }

    /// 补录历史库中不存在的活跃便签（只补缺失项，不覆盖已有快照）。
    /// 用于首次启用历史库时把旧版本留下的便签同步进来。
    pub fn backfill(&self, notes: &[Note]) -> Result<(), String> {
        let mut conn = self.lock()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("开始补录事务失败: {e}"))?;

        for note in notes {
            let plain_text = html_to_text(&note.content_html);
            if plain_text.trim().is_empty() {
                continue;
            }
            tx.execute(
                "INSERT OR IGNORE INTO archived_notes
                    (note_id, content_html, plain_text, color, saved_at, deleted_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, NULL)",
                params![
                    note.id,
                    note.content_html,
                    plain_text,
                    note.color,
                    note.updated_at
                ],
            )
            .map_err(|e| format!("补录历史记录失败: {e}"))?;
        }

        tx.commit().map_err(|e| format!("提交补录事务失败: {e}"))
    }

    /// 软删除：标记 deletedAt，记录仍可被找回。返回是否命中了未删除的记录。
    pub fn soft_delete(&self, note_id: &str) -> Result<bool, String> {
        let conn = self.lock()?;
        let changed = conn
            .execute(
                "UPDATE archived_notes SET deleted_at = ?2
                 WHERE note_id = ?1 AND deleted_at IS NULL",
                params![note_id, now_iso()],
            )
            .map_err(|e| format!("删除历史记录失败: {e}"))?;
        Ok(changed > 0)
    }

    /// 恢复后清除软删除标记，保留快照以备再次归档。
    pub fn clear_deleted(&self, note_id: &str) -> Result<(), String> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE archived_notes SET deleted_at = NULL WHERE note_id = ?1",
            params![note_id],
        )
        .map_err(|e| format!("恢复历史记录失败: {e}"))?;
        Ok(())
    }
}

fn row_to_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<ArchiveRecord> {
    Ok(ArchiveRecord {
        note_id: row.get(0)?,
        content_html: row.get(1)?,
        plain_text: row.get(2)?,
        color: row.get(3)?,
        saved_at: row.get(4)?,
        deleted_at: row.get(5)?,
    })
}

/// 转义 LIKE 通配符，让用户输入的 % 和 _ 按字面匹配。
fn escape_like(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// 从 HTML 提取纯文本：块级标签换行，保留可读的段落结构。
fn html_to_text(html: &str) -> String {
    let mut raw = String::new();
    let mut tag = String::new();
    let mut in_tag = false;

    for ch in html.chars() {
        if in_tag {
            if ch == '>' {
                in_tag = false;
                let name = tag
                    .trim_start_matches('/')
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let closing_block = tag.starts_with('/')
                    && matches!(
                        name.as_str(),
                        "p" | "div"
                            | "li"
                            | "h1"
                            | "h2"
                            | "h3"
                            | "h4"
                            | "h5"
                            | "h6"
                            | "blockquote"
                            | "pre"
                    );
                if closing_block || name == "br" {
                    raw.push('\n');
                }
                tag.clear();
            } else {
                tag.push(ch);
            }
            continue;
        }
        if ch == '<' {
            in_tag = true;
            tag.clear();
        } else {
            raw.push(ch);
        }
    }

    let decoded = decode_entities(&raw);
    let mut text = String::new();
    let mut last_blank = true;
    for line in decoded.lines() {
        let line = line.trim();
        if line.is_empty() {
            if !last_blank && !text.is_empty() {
                text.push('\n');
            }
            last_blank = true;
        } else {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(line);
            text.push('\n');
            last_blank = false;
        }
    }
    text.trim().to_string()
}

fn decode_entities(input: &str) -> String {
    input
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_archive() -> (Archive, PathBuf) {
        let dir = std::env::temp_dir().join(format!("freednotes-archive-{}", uuid::Uuid::new_v4()));
        (Archive::new(dir.clone()).unwrap(), dir)
    }

    fn note_with(html: &str) -> Note {
        let mut note = Note::new("#FFF3B0".to_string());
        note.content_html = html.to_string();
        note
    }

    #[test]
    fn save_and_list_snapshot() {
        let (archive, dir) = temp_archive();
        let note = note_with("<p>第一行</p><p>第二行 <strong>加粗</strong></p>");

        let saved = archive.save_snapshot(&note).unwrap();
        assert_eq!(saved.note_id, note.id);
        assert!(saved.plain_text.contains("第一行"));

        let list = archive.list(None, false).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].plain_text, "第一行\n第二行 加粗");

        // 重复保存 = 覆盖快照，不新增记录
        let mut updated = note.clone();
        updated.content_html = "<p>改后的内容</p>".to_string();
        archive.save_snapshot(&updated).unwrap();
        let list = archive.list(None, false).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].plain_text, "改后的内容");

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn backfill_only_adds_missing_notes() {
        let (archive, dir) = temp_archive();
        let existing = note_with("<p>已存在</p>");
        archive.save_snapshot(&existing).unwrap();
        let saved_at = archive.get(&existing.id).unwrap().unwrap().saved_at;

        let fresh = note_with("<p>补录内容</p>");
        let blank = note_with("<p> </p>");
        archive
            .backfill(&[existing.clone(), fresh.clone(), blank.clone()])
            .unwrap();

        let list = archive.list(None, true).unwrap();
        assert_eq!(list.len(), 2);
        // 已有快照不被覆盖，空便签不补录
        assert_eq!(
            archive.get(&existing.id).unwrap().unwrap().saved_at,
            saved_at
        );
        assert_eq!(
            archive.get(&fresh.id).unwrap().unwrap().plain_text,
            "补录内容"
        );
        assert!(archive.get(&blank.id).unwrap().is_none());

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn backup_creates_readable_copy() {
        let (archive, dir) = temp_archive();
        let note = note_with("<p>备份内容</p>");
        archive.save_snapshot(&note).unwrap();
        archive.checkpoint().unwrap();

        let backup = dir.join("backup.db");
        archive.backup_to(&backup).unwrap();
        assert!(backup.exists());

        let conn = Connection::open(&backup).unwrap();
        let text: String = conn
            .query_row(
                "SELECT plain_text FROM archived_notes WHERE note_id = ?1",
                params![note.id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(text, "备份内容");

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn empty_note_rejected() {
        let (archive, dir) = temp_archive();
        let note = note_with("<p> </p>");
        assert!(archive.save_snapshot(&note).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn search_and_soft_delete_flow() {
        let (archive, dir) = temp_archive();
        let alpha = note_with("<p>买牛奶</p>");
        let beta = note_with("<p>写周报</p>");
        archive.save_snapshot(&alpha).unwrap();
        archive.save_snapshot(&beta).unwrap();

        let hits = archive.list(Some("牛奶"), false).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].note_id, alpha.id);

        // 用户输入 % 时按字面匹配，而不是通配
        assert!(archive.list(Some("%"), false).unwrap().is_empty());

        assert!(archive.soft_delete(&alpha.id).unwrap());
        assert_eq!(archive.list(None, false).unwrap().len(), 1);
        assert_eq!(archive.list(None, true).unwrap().len(), 2);
        // 重复软删除不会刷新 deletedAt
        assert!(!archive.soft_delete(&alpha.id).unwrap());

        archive.clear_deleted(&alpha.id).unwrap();
        assert_eq!(archive.list(None, false).unwrap().len(), 2);

        let _ = std::fs::remove_dir_all(dir);
    }
}
