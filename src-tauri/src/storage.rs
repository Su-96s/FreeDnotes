use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::models::{Note, Settings};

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
