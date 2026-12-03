use super::query::{parse, Term};
use crate::{
    model::*,
    security::{open, seal, FileKeyProvider, KeyProvider, SecretKey},
};
use anyhow::{bail, Context, Result};
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub struct HistoryStore {
    conn: Connection,
    key: SecretKey,
    clips: HashMap<String, Clip>,
    tags: Vec<Tag>,
    settings: Settings,
    path: PathBuf,
}
impl HistoryStore {
    pub fn open(directory: &Path) -> Result<Self> {
        let path = directory.join("history.db");
        let existing = path.exists() && path.metadata()?.len() > 0;
        let key = FileKeyProvider::new(directory.join("vault.key")).load_or_create(existing)?;
        let conn = Connection::open(&path)?;
        let version: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version > 1 {
            bail!("历史数据来自较新版本，拒绝修改");
        }
        conn.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA synchronous=FULL; CREATE TABLE IF NOT EXISTS records(id TEXT PRIMARY KEY, kind TEXT NOT NULL, data BLOB NOT NULL); PRAGMA user_version=1;")?;
        let mut store = Self {
            conn,
            key,
            clips: HashMap::new(),
            tags: Vec::new(),
            settings: Settings::default(),
            path,
        };
        let mut statement = store.conn.prepare("SELECT id,kind,data FROM records")?;
        let rows = statement.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Vec<u8>>(2)?,
            ))
        })?;
        for row in rows {
            let (id, kind, data) = row?;
            let plain = open(&store.key, &id, &kind, &data)?;
            match kind.as_str() {
                "clip" => {
                    let clip: Clip = serde_json::from_slice(&plain).context("历史记录损坏")?;
                    if clip.id != id {
                        bail!("历史记录身份不匹配");
                    }
                    store.clips.insert(id, Clip { png: None, ..clip });
                }
                "tags" => store.tags = serde_json::from_slice(&plain)?,
                "settings" => store.settings = serde_json::from_slice(&plain)?,
                _ => bail!("未知记录类型"),
            }
        }
        drop(statement);
        #[cfg(target_os = "macos")]
        if existing && store.settings.shortcut == "Command+Shift+V" {
            let mut settings = store.settings.clone();
            settings.shortcut = "Alt+Space".into();
            store.save_settings(settings)?;
        }
        if !existing {
            store.persist("settings", "settings", &store.settings)?;
            store.persist("tags", "tags", &store.tags)?;
        }
        Ok(store)
    }
    fn persist<T: serde::Serialize>(&self, id: &str, kind: &str, value: &T) -> Result<()> {
        let bytes = seal(&self.key, id, kind, &serde_json::to_vec(value)?)?;
        self.conn.execute("INSERT INTO records(id,kind,data) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET data=excluded.data",params![id,kind,bytes])?;
        Ok(())
    }
    pub fn detail(&self, id: &str) -> Result<Clip> {
        let bytes: Vec<u8> = self
            .conn
            .query_row(
                "SELECT data FROM records WHERE id=?1 AND kind='clip'",
                [id],
                |r| r.get(0),
            )
            .context("历史条目不存在")?;
        Ok(serde_json::from_slice(&open(
            &self.key, id, "clip", &bytes,
        )?)?)
    }
    pub fn capture(&mut self, input: CaptureInput, now_ms: i64) -> Result<Option<String>> {
        let (kind, text, png, width, height, content) = match input {
            CaptureInput::Text(text) => {
                if text.len() > 1024 * 1024 {
                    bail!("文本超过 1 MiB，已跳过");
                }
                if text.is_empty() {
                    return Ok(None);
                }
                let content = text.as_bytes().to_vec();
                ("text", Some(text), None, None, None, content)
            }
            CaptureInput::Image(bytes) => {
                if bytes.len() > 20 * 1024 * 1024 {
                    bail!("图片超过 20 MiB，已跳过");
                }
                let reader = image::ImageReader::with_format(
                    std::io::Cursor::new(&bytes),
                    image::ImageFormat::Png,
                );
                let (w, h) = reader.into_dimensions().context("图片格式无效")?;
                if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 40_000_000 {
                    bail!("图片超过 40MP，已跳过");
                }
                image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
                    .context("图片数据损坏")?;
                ("image", None, Some(bytes.clone()), Some(w), Some(h), bytes)
            }
        };
        let digest = format!("{kind}:{:x}", Sha256::digest(&content));
        if let Some(old) = self.clips.values().find(|c| c.digest == digest) {
            let mut clip = self.detail(&old.id)?;
            clip.copied_at = now_ms;
            let id = clip.id.clone();
            self.persist(&id, "clip", &clip)?;
            clip.png = None;
            self.clips.insert(id.clone(), clip);
            return Ok(Some(id));
        }
        let id = Uuid::new_v4().to_string();
        let title = if kind == "image" {
            format!("图片 · {} × {}", width.unwrap(), height.unwrap())
        } else {
            text.as_deref()
                .unwrap_or("")
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(80)
                .collect()
        };
        let mut clip = Clip {
            id: id.clone(),
            kind: kind.into(),
            text,
            png,
            title,
            created_at: now_ms,
            copied_at: now_ms,
            favorite: false,
            tag_ids: Vec::new(),
            digest,
            width,
            height,
        };
        self.persist(&id, "clip", &clip)?;
        clip.png = None;
        self.clips.insert(id.clone(), clip);
        Ok(Some(id))
    }
    pub fn search(&self, request: SearchRequest) -> Result<SearchPage> {
        if request.limit == 0 || request.limit > 50 {
            bail!("分页大小必须为 1–50");
        }
        if let Some(kind) = &request.kind {
            if kind != "text" && kind != "image" {
                bail!("类型筛选无效");
            }
        }
        let terms = parse(&request.query)?;
        let mut clips: Vec<_> = self
            .clips
            .values()
            .filter(|c| {
                if request.favorite_only && !c.favorite {
                    return false;
                }
                if request.kind.as_ref().is_some_and(|k| k != &c.kind)
                    || request
                        .tag_id
                        .as_ref()
                        .is_some_and(|id| !c.tag_ids.contains(id))
                {
                    return false;
                }
                let tags: Vec<_> = self
                    .tags
                    .iter()
                    .filter(|t| c.tag_ids.contains(&t.id))
                    .map(|t| t.name.to_lowercase())
                    .collect();
                let haystack = format!(
                    "{} {} {}",
                    c.title,
                    c.text.as_deref().unwrap_or(""),
                    tags.join(" ")
                )
                .to_lowercase();
                terms.iter().all(|t| match t {
                    Term::Content(s) => haystack.contains(s),
                    Term::Tag(s) => tags.contains(s),
                })
            })
            .collect();
        clips.sort_by(|a, b| b.copied_at.cmp(&a.copied_at).then(a.id.cmp(&b.id)));
        Ok(SearchPage {
            total: clips.len(),
            items: clips
                .into_iter()
                .skip(request.offset)
                .take(request.limit)
                .map(Clip::summary)
                .collect(),
        })
    }
    pub fn set_title(&mut self, id: &str, title: &str) -> Result<()> {
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 120 || title.chars().any(char::is_control) {
            bail!("标题需为 1–120 个字符");
        }
        let mut clip = self.detail(id)?;
        clip.title = title.into();
        self.persist(id, "clip", &clip)?;
        clip.png = None;
        self.clips.insert(id.into(), clip);
        Ok(())
    }
    pub fn set_favorite(&mut self, id: &str, value: bool) -> Result<()> {
        let mut clip = self.detail(id)?;
        clip.favorite = value;
        self.persist(id, "clip", &clip)?;
        clip.png = None;
        self.clips.insert(id.into(), clip);
        Ok(())
    }
    pub fn tags(&self) -> Vec<Tag> {
        self.tags.clone()
    }
    fn normalize_tag(name: &str) -> Result<String> {
        let name = name.trim();
        if name.is_empty()
            || name.chars().count() > 40
            || name.chars().any(|c| c.is_control() || c == '"' || c == '#')
        {
            bail!("标签需为 1–40 个字符，不能包含 #、引号或控制字符");
        }
        Ok(name.into())
    }
    pub fn create_tag(&mut self, name: &str) -> Result<Tag> {
        let name = Self::normalize_tag(name)?;
        if let Some(tag) = self
            .tags
            .iter()
            .find(|t| t.name.to_lowercase() == name.to_lowercase())
        {
            return Ok(tag.clone());
        }
        let tag = Tag {
            id: Uuid::new_v4().to_string(),
            name,
        };
        let mut tags = self.tags.clone();
        tags.push(tag.clone());
        self.persist("tags", "tags", &tags)?;
        self.tags = tags;
        Ok(tag)
    }
    pub fn rename_tag(&mut self, id: &str, name: &str) -> Result<()> {
        let name = Self::normalize_tag(name)?;
        if self
            .tags
            .iter()
            .any(|t| t.id != id && t.name.to_lowercase() == name.to_lowercase())
        {
            bail!("标签名称已存在");
        }
        let mut tags = self.tags.clone();
        tags.iter_mut()
            .find(|t| t.id == id)
            .context("标签不存在")?
            .name = name;
        self.persist("tags", "tags", &tags)?;
        self.tags = tags;
        Ok(())
    }
    pub fn set_tags(&mut self, id: &str, tag_ids: Vec<String>) -> Result<()> {
        if tag_ids
            .iter()
            .any(|id| !self.tags.iter().any(|t| &t.id == id))
        {
            bail!("标签不存在");
        }
        let mut clip = self.detail(id)?;
        clip.tag_ids = tag_ids;
        clip.tag_ids.sort();
        clip.tag_ids.dedup();
        self.persist(id, "clip", &clip)?;
        clip.png = None;
        self.clips.insert(id.into(), clip);
        Ok(())
    }
    pub fn delete_tag(&mut self, id: &str) -> Result<()> {
        if !self.tags.iter().any(|t| t.id == id) {
            bail!("标签不存在");
        }
        let tags: Vec<_> = self.tags.iter().filter(|t| t.id != id).cloned().collect();
        let ids: Vec<_> = self
            .clips
            .values()
            .filter(|c| c.tag_ids.iter().any(|t| t == id))
            .map(|c| c.id.clone())
            .collect();
        let mut updated = Vec::new();
        for clip_id in ids {
            let mut c = self.detail(&clip_id)?;
            c.tag_ids.retain(|t| t != id);
            updated.push(c);
        }
        let tag_data = seal(&self.key, "tags", "tags", &serde_json::to_vec(&tags)?)?;
        let tx = self.conn.transaction()?;
        tx.execute("UPDATE records SET data=?1 WHERE id='tags'", [tag_data])?;
        for clip in &updated {
            let data = seal(&self.key, &clip.id, "clip", &serde_json::to_vec(clip)?)?;
            tx.execute(
                "UPDATE records SET data=?1 WHERE id=?2",
                params![data, clip.id],
            )?;
        }
        tx.commit()?;
        self.tags = tags;
        for mut c in updated {
            c.png = None;
            self.clips.insert(c.id.clone(), c);
        }
        Ok(())
    }
    pub fn delete(&mut self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM records WHERE id=?1 AND kind='clip'", [id])?;
        self.clips.remove(id);
        Ok(())
    }
    pub fn clear(&mut self) -> Result<()> {
        self.conn
            .execute("DELETE FROM records WHERE kind='clip'", [])?;
        self.clips.clear();
        Ok(())
    }
    pub fn settings(&self) -> Settings {
        self.settings.clone()
    }
    pub fn save_settings(&mut self, settings: Settings) -> Result<()> {
        if !(1..=3650).contains(&settings.retention_days)
            || !(1..=5000).contains(&settings.max_history)
            || !["system", "light", "dark"].contains(&settings.theme.as_str())
            || settings.shortcut.len() > 100
        {
            bail!("设置值无效");
        }
        self.persist("settings", "settings", &settings)?;
        self.settings = settings;
        Ok(())
    }
    pub fn prune(&mut self, now_ms: i64) -> Result<bool> {
        let cutoff = now_ms - i64::from(self.settings.retention_days) * 86400000;
        let mut clips: Vec<_> = self.clips.values().filter(|c| !c.favorite).collect();
        clips.sort_by_key(|c| std::cmp::Reverse(c.copied_at));
        let ids: Vec<_> = clips
            .iter()
            .enumerate()
            .filter(|(i, c)| *i >= self.settings.max_history || c.copied_at < cutoff)
            .map(|(_, c)| c.id.clone())
            .collect();
        let tx = self.conn.transaction()?;
        for id in &ids {
            tx.execute("DELETE FROM records WHERE id=?1", [id])?;
        }
        tx.commit()?;
        let changed = !ids.is_empty();
        for id in ids {
            self.clips.remove(&id);
        }
        Ok(changed)
    }
    pub fn bytes_used(&self) -> u64 {
        std::fs::metadata(&self.path).map(|m| m.len()).unwrap_or(0)
    }
}
