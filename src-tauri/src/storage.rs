use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::models::{Note, Settings};

/// 便携模式：数据放在 exe 同级的 data 目录，复制整个文件夹即可迁移到另一台电脑。
/// 目录不可写（例如装在受保护的系统路径）时回退到用户目录。
pub fn resolve_data_dir(legacy: PathBuf) -> PathBuf {
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf));
    match exe_dir {
        Some(dir) => resolve_data_dir_in(&dir, legacy),
        None => legacy,
    }
}

fn resolve_data_dir_in(exe_dir: &Path, legacy: PathBuf) -> PathBuf {
    let portable = exe_dir.join("data");
    if portable == legacy {
        return legacy;
    }
    if !ensure_writable(&portable) {
        return legacy;
    }
    migrate_legacy(&legacy, &portable);
    portable
}

/// 创建目录并写入探测文件，确认当前用户有写权限。
fn ensure_writable(dir: &Path) -> bool {
    if fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(".write-probe");
    if fs::write(&probe, b"1").is_err() {
        return false;
    }
    let _ = fs::remove_file(&probe);
    true
}

/// 首次启用便携目录时，把旧版本留在用户目录的数据复制过来，
/// 避免升级后看不到原有便签与历史记录。完成后写入标记，不再重复迁移。
fn migrate_legacy(legacy: &Path, portable: &Path) {
    let marker = portable.join(".initialized");
    if marker.exists() {
        return;
    }
    for name in [
        "notes.json",
        "notes.backup.json",
        "settings.json",
        "archive.db",
        "archive.db-wal",
    ] {
        let source = legacy.join(name);
        let target = portable.join(name);
        if source.exists() && !target.exists() {
            let _ = fs::copy(&source, &target);
        }
    }
    let _ = fs::write(&marker, b"FreeDnotes portable data\n");
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn notes_path(&self) -> PathBuf {
        self.dir.join("notes.json")
    }

    pub fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    pub fn backup_path(&self) -> PathBuf {
        self.dir.join("notes.backup.json")
    }

    pub fn ensure_dir(&self) -> Result<(), String> {
        fs::create_dir_all(&self.dir).map_err(|e| format!("创建数据目录失败: {e}"))
    }

    /// 读取活跃便签。主文件损坏时回退到备份，并用备份恢复主文件。
    pub fn load_notes(&self) -> Result<Vec<Note>, String> {
        let path = self.notes_path();
        if !path.exists() {
            return Ok(Vec::new());
        }

        match read_json::<Vec<Note>>(&path) {
            Ok(notes) => Ok(notes),
            Err(primary_err) => {
                if !self.backup_path().exists() {
                    return Err(format!("读取便签数据失败: {primary_err}"));
                }
                let notes = read_json::<Vec<Note>>(&self.backup_path()).map_err(|backup_err| {
                    format!("便签数据损坏（{primary_err}），备份也无法读取（{backup_err}）")
                })?;
                let _ = self.write_atomic(&path, &notes);
                Ok(notes)
            }
        }
    }

    /// 覆盖前把旧文件复制为备份，再原子写入新内容。
    pub fn save_notes(&self, notes: &[Note]) -> Result<(), String> {
        self.ensure_dir()?;
        let path = self.notes_path();
        if path.exists() {
            fs::copy(&path, self.backup_path()).map_err(|e| format!("备份便签数据失败: {e}"))?;
        }
        self.write_atomic(&path, notes)
    }

    pub fn load_settings(&self) -> Result<Settings, String> {
        let path = self.settings_path();
        if !path.exists() {
            return Ok(Settings::default());
        }
        read_json::<Settings>(&path)
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), String> {
        self.ensure_dir()?;
        self.write_atomic(&self.settings_path(), settings)
    }

    /// 先写临时文件并落盘，再 rename 覆盖目标，避免断电留下半个文件。
    fn write_atomic<T: serde::Serialize + ?Sized>(&self, path: &Path, value: &T) -> Result<(), String> {
        self.ensure_dir()?;
        let json = serde_json::to_vec_pretty(value).map_err(|e| format!("序列化失败: {e}"))?;
        let tmp = path.with_extension("json.tmp");

        {
            let mut file = fs::File::create(&tmp).map_err(|e| format!("创建临时文件失败: {e}"))?;
            file.write_all(&json)
                .map_err(|e| format!("写入临时文件失败: {e}"))?;
            file.sync_all().map_err(|e| format!("落盘失败: {e}"))?;
        }

        fs::rename(&tmp, path).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("替换数据文件失败: {e}")
        })
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let bytes = fs::read(path).map_err(|e| format!("读取 {} 失败: {e}", path.display()))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("解析 {} 失败: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_store() -> Store {
        let dir = std::env::temp_dir().join(format!("freednotes-test-{}", uuid::Uuid::new_v4()));
        Store::new(dir)
    }

    fn cleanup(store: &Store) {
        let _ = fs::remove_dir_all(&store.dir);
    }

    #[test]
    fn notes_roundtrip() {
        let store = temp_store();
        assert!(store.load_notes().unwrap().is_empty());

        let note = Note::new("#FFF3B0".to_string());
        store.save_notes(&[note.clone()]).unwrap();

        let loaded = store.load_notes().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, note.id);
        assert_eq!(loaded[0].color, "#FFF3B0");
        cleanup(&store);
    }

    #[test]
    fn corrupt_notes_falls_back_to_backup() {
        let store = temp_store();
        let note = Note::new("#FFF3B0".to_string());
        store.save_notes(&[note.clone()]).unwrap();
        // 第二次保存才会生成备份
        store.save_notes(&[note.clone()]).unwrap();
        assert!(store.backup_path().exists());

        fs::write(store.notes_path(), b"{broken").unwrap();

        let loaded = store.load_notes().unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].id, note.id);
        cleanup(&store);
    }

    #[test]
    fn portable_dir_is_used_next_to_exe() {
        let root = std::env::temp_dir().join(format!("freednotes-portable-{}", uuid::Uuid::new_v4()));
        let exe_dir = root.join("app");
        let legacy = root.join("legacy");
        fs::create_dir_all(&exe_dir).unwrap();
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("notes.json"), b"[]").unwrap();

        let resolved = resolve_data_dir_in(&exe_dir, legacy.clone());
        assert_eq!(resolved, exe_dir.join("data"));
        // 旧数据被一次性迁移过来
        assert!(resolved.join("notes.json").exists());
        assert!(resolved.join(".initialized").exists());

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn migration_runs_only_once() {
        let root = std::env::temp_dir().join(format!("freednotes-portable-{}", uuid::Uuid::new_v4()));
        let exe_dir = root.join("app");
        let legacy = root.join("legacy");
        fs::create_dir_all(&exe_dir).unwrap();
        fs::create_dir_all(&legacy).unwrap();
        fs::write(legacy.join("notes.json"), b"[]").unwrap();

        let portable = resolve_data_dir_in(&exe_dir, legacy.clone());
        // 用户清空便携目录后，不应再次从旧目录拉回旧数据
        fs::remove_file(portable.join("notes.json")).unwrap();
        fs::write(legacy.join("notes.json"), b"[1]").unwrap();

        let again = resolve_data_dir_in(&exe_dir, legacy);
        assert_eq!(again, portable);
        assert!(!again.join("notes.json").exists());

        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn settings_default_and_roundtrip() {
        let store = temp_store();
        let defaults = store.load_settings().unwrap();
        assert_eq!(defaults.language, "zh-CN");
        assert_eq!(defaults.custom_palette.len(), 8);

        let mut settings = defaults;
        settings.language = "en".to_string();
        settings.auto_launch = true;
        store.save_settings(&settings).unwrap();

        let loaded = store.load_settings().unwrap();
        assert_eq!(loaded.language, "en");
        assert!(loaded.auto_launch);
        cleanup(&store);
    }
}
