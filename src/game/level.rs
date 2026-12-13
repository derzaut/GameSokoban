// src/game/level.rs
use crate::game::state::{ErrorKind, State};

/// Пары "ключ → значение" из шапки файла.
/// Порядок сохраняется, повторные ключи перезаписываются.
#[derive(Debug, Default, Clone)]
pub struct LevelMetadata {
    pub(crate) fields: Vec<(String, String)>,
}

impl LevelMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<String>) {
        let key = key.into();
        let value = value.into();
        if let Some(slot) = self.fields.iter_mut().find(|(k, _)| k == &key) {
            slot.1 = value;
        } else {
            self.fields.push((key, value));
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
            .map(|(_, v)| v.as_str())
    }

    pub fn title(&self) -> Option<&str> {
        self.get("Title")
    }
    pub fn description(&self) -> Option<&str> {
        self.get("Description")
    }
    pub fn author(&self) -> Option<&str> {
        self.get("Author")
    }
    pub fn email(&self) -> Option<&str> {
        self.get("Email")
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.fields.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
    pub fn summary(&self) -> String {
        self.iter()
            .map(|(k, v)| format!("{}: {}", k, v))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Debug)]
pub struct LevelError {
    pub(crate) level_index: usize,
    pub(crate) kind: ErrorKind,
}

impl std::fmt::Display for LevelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "уровень #{}: {}", self.level_index, self.kind)
    }
}

impl std::error::Error for LevelError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.kind)
    }
}

#[derive(Debug)]
pub struct LevelSet {
    pub metadata: LevelMetadata,
    pub levels: Vec<State>,
}

impl LevelSet {
    pub fn new(metadata: LevelMetadata, levels: Vec<State>) -> Self {
        Self { metadata, levels }
    }

    pub fn iter(&self) -> impl Iterator<Item = &State> {
        self.levels.iter()
    }

    pub fn into_data(self) -> (LevelMetadata, Vec<State>) {
        (self.metadata, self.levels)
    }
}
