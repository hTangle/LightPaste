use serde::{Deserialize, Serialize};
#[derive(Clone)]
pub enum CaptureInput {
    Text(String),
    Image(Vec<u8>),
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Clip {
    pub id: String,
    pub kind: String,
    pub text: Option<String>,
    pub png: Option<Vec<u8>>,
    pub title: String,
    pub created_at: i64,
    pub copied_at: i64,
    pub favorite: bool,
    pub tag_ids: Vec<String>,
    pub digest: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub name: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub retention_days: u32,
    pub max_history: usize,
    pub shortcut: String,
    pub auto_paste: bool,
    pub theme: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            retention_days: 30,
            max_history: 5000,
            shortcut: if cfg!(target_os = "macos") {
                "Alt+Space"
            } else {
                "Control+Shift+V"
            }
            .into(),
            auto_paste: false,
            theme: "system".into(),
        }
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchRequest {
    pub query: String,
    pub kind: Option<String>,
    pub favorite_only: bool,
    pub tag_id: Option<String>,
    pub offset: usize,
    pub limit: usize,
}
impl Default for SearchRequest {
    fn default() -> Self {
        Self {
            query: String::new(),
            kind: None,
            favorite_only: false,
            tag_id: None,
            offset: 0,
            limit: 50,
        }
    }
}
#[derive(Clone, Serialize)]
pub struct SearchItem {
    pub id: String,
    pub kind: String,
    pub title: String,
    pub preview: String,
    pub copied_at: i64,
    pub favorite: bool,
    pub tag_ids: Vec<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}
#[derive(Serialize)]
pub struct SearchPage {
    pub items: Vec<SearchItem>,
    pub total: usize,
}
#[derive(Serialize)]
pub struct ClipDetail {
    pub item: SearchItem,
    pub text: Option<String>,
    pub image_base64: Option<String>,
}
impl Clip {
    pub fn summary(&self) -> SearchItem {
        SearchItem {
            id: self.id.clone(),
            kind: self.kind.clone(),
            title: self.title.clone(),
            preview: self
                .text
                .as_deref()
                .unwrap_or("PNG 图片")
                .chars()
                .take(240)
                .collect(),
            copied_at: self.copied_at,
            favorite: self.favorite,
            tag_ids: self.tag_ids.clone(),
            width: self.width,
            height: self.height,
        }
    }
}
