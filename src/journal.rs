//! Persisted state has a deliberately narrow schema. Conversations, OS
//! handles, mouse coordinates and model credentials have no representation.
use crate::{learning::Learning, life::Life};
use serde::{Deserialize, Serialize};

pub const NOTE_LIMIT: usize = 32;
pub const NOTE_LENGTH: usize = 120;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Notes {
    items: Vec<String>,
}
impl Notes {
    pub fn items(&self) -> &[String] {
        &self.items
    }
    pub fn remember(&mut self, raw: &str) -> Result<(), &'static str> {
        let text = raw.trim();
        if text.is_empty() {
            return Err("写下想让我记住的一句话。");
        }
        if text.chars().count() > NOTE_LENGTH || text.chars().any(char::is_control) {
            return Err("每条记忆最多 120 个字，请写在一行内。");
        }
        if let Some(i) = self.items.iter().position(|item| item == text) {
            self.items.remove(i);
        } else if self.items.len() >= NOTE_LIMIT {
            return Err("记忆册已有 32 条。先忘掉一条，再添新的。");
        }
        self.items.insert(0, text.to_owned());
        Ok(())
    }
    pub fn forget(&mut self, i: usize) -> bool {
        if i >= self.items.len() {
            return false;
        }
        self.items.remove(i);
        true
    }
    pub fn clear(&mut self) {
        self.items.clear();
    }
    /// A nickname is only recognized in an explicitly saved, short directive.
    /// It isn't copied into another field, so deleting the note also forgets it.
    pub fn nickname(&self) -> Option<&str> {
        self.items.iter().find_map(|item| Self::nickname_in(item))
    }
    pub(crate) fn nickname_in(item: &str) -> Option<&str> {
        let tail = ["叫我", "可以叫我", "你可以叫我", "我的昵称是", "我的名字是"]
            .into_iter()
            .find_map(|prefix| item.strip_prefix(prefix))?;
        let name = tail.trim_matches([' ', ':', '：', '。', '「', '」']);
        (!name.is_empty()
            && name.chars().count() <= 16
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || matches!(c, '·' | '-' | '_')))
        .then_some(name)
    }
    /// Language-independent overlap, with stronger weight on adjacent pairs.
    /// Recency breaks ties. Empty queries intentionally return the latest note.
    pub fn recall(&self, query: &str) -> Option<&str> {
        let key: Vec<_> = query
            .to_lowercase()
            .chars()
            .filter(|c| c.is_alphanumeric())
            .take(160)
            .collect();
        let mut best = None;
        let mut max = 0;
        if key.is_empty() {
            return self.items.first().map(String::as_str);
        }
        for note in &self.items {
            let words: Vec<_> = note.to_lowercase().chars().collect();
            let score = key
                .windows(2)
                .filter(|pair| words.windows(2).any(|s| s == *pair))
                .count()
                * 5
                + key.iter().filter(|c| words.contains(c)).count();
            if score > max && (key.len() == 1 || score >= 2) {
                max = score;
                best = Some(note.as_str());
            }
        }
        best
    }
}

/// Explicit placement preference. Only a side and percentage of the
/// available height are meaningful across boots and monitor changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dock {
    Left(u8),
    Right(u8),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Options {
    pub size: u8,
    pub quiet: bool,
    pub reduced: bool,
    pub perch: bool,
    pub pointer: bool,
    pub hide_fullscreen: bool,
    pub economy: bool,
    pub topmost: bool,
    pub chatter: bool,
    pub dock: Option<Dock>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            size: 1,
            quiet: false,
            reduced: false,
            perch: true,
            pointer: true,
            hide_fullscreen: true,
            economy: false,
            topmost: true,
            chatter: true,
            dock: None,
        }
    }
}
impl Options {
    pub fn scale(&self, dpi: u32) -> f32 {
        [0.28, 0.37, 0.56, 0.83][self.size.min(3) as usize] * (dpi as f32 / 96.).clamp(0.75, 3.)
    }
}

pub const SCHEMA: u8 = 1;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Journal {
    pub version: u8,
    #[serde(default)]
    pub life: Life,
    #[serde(default)]
    pub options: Options,
    #[serde(default)]
    pub notes: Notes,
    #[serde(default)]
    pub learning: Learning,
}
impl Default for Journal {
    fn default() -> Self {
        Self {
            version: SCHEMA,
            life: Life::default(),
            options: Options::default(),
            notes: Notes::default(),
            learning: Learning::default(),
        }
    }
}
impl Journal {
    pub fn decode(data: &[u8]) -> Result<Self, &'static str> {
        if data.len() > 262144 {
            return Err("本地记录异常，已停止读取和写入。");
        }
        let mut v: Self =
            serde_json::from_slice(data).map_err(|_| "本地记录无法识别，已停止写入。")?;
        if v.version != SCHEMA {
            return Err("本地记录版本不兼容，已停止写入。");
        }
        v.life.normalize();
        v.options.size = v.options.size.min(3);
        v.learning.normalize();
        v.notes.items.truncate(NOTE_LIMIT);
        v.notes
            .items
            .retain(|s| s.chars().count() <= NOTE_LENGTH && !s.chars().any(char::is_control));
        Ok(v)
    }
}
