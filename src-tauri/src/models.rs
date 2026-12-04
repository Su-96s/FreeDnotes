use serde::{Deserialize, Serialize};

pub const DEFAULT_COLOR: &str = "#FFF3B0";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub content_html: String,
    pub color: String,
    pub radius: f32,
    pub shadow: f32,
    pub opacity: f32,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub pinned: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl Note {
    pub fn new(color: String) -> Self {
        let now = now_iso();
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            content_html: String::new(),
            color,
            radius: 12.0,
            shadow: 0.6,
            opacity: 1.0,
            x: 0.0,
            y: 0.0,
            width: 520.0,
            height: 640.0,
            pinned: false,
            created_at: now.clone(),
            updated_at: now,
        }
    }

    /// 用历史库快照重建一张活跃便签（窗口位置交给打开逻辑居中）。
    pub fn from_archive(note_id: String, content_html: String, color: String) -> Self {
        let now = now_iso();
        Self {
            id: note_id,
            content_html,
            color,
            radius: 12.0,
            shadow: 0.6,
            opacity: 1.0,
            x: 0.0,
            y: 0.0,
            width: 520.0,
            height: 640.0,
            pinned: false,
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub auto_launch: bool,
    pub language: String,
    pub default_color: String,
    pub custom_palette: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            auto_launch: false,
            language: "zh-CN".to_string(),
            default_color: DEFAULT_COLOR.to_string(),
            custom_palette: [
                "#FFF3B0", "#FFD6E0", "#CDE7FF", "#D8F5D0", "#E6DCFF", "#EDEDED", "#FFE0B2",
                "#B2F0EB",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
        }
    }
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
