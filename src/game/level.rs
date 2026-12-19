// src/game/level.rs
use crate::game::state::{State, StateError};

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
        if let Some(slot) = self
            .fields
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(&key))
        {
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
    /// Дописывает текст к значению существующего ключа.
    /// Используется для многострочных значений (продолжения с отступом).
    pub fn append_to_value(&mut self, key: &str, addition: &str) {
        if let Some(slot) = self
            .fields
            .iter_mut()
            .find(|(k, _)| k.eq_ignore_ascii_case(key))
        {
            if !slot.1.is_empty() {
                slot.1.push(' ');
            }
            slot.1.push_str(addition);
        } else {
            self.fields.push((key.to_string(), addition.to_string()));
        }
    }
    pub fn is_empty(&self) -> bool {
        self.fields.is_empty()
    }
}

/// 1-based порядковый номер в файле (не Id)
/// kind: ошибка парсера уровня
#[derive(Debug, PartialEq)]
pub struct LevelError {
    pub level_index: usize,
    pub kind: StateError,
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
/// Структура уровня
/// state: состояние уровня
/// title: Название уровня — Some, если в файле был Title: после карты или Id в Xml
#[derive(Debug, Clone)]
pub struct Level {
    pub state: State,
    pub title: Option<String>,
}

impl Level {
    pub fn new(state: State, title: Option<String>) -> Self {
        Self { state, title }
    }
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }
}
/// Набор уровней с метаданными
/// metadata: метаданные уровня (заголовок, автор, описание)
/// levels: вектор уровней
#[derive(Debug)]
pub struct LevelSet {
    pub metadata: LevelMetadata,
    pub levels: Vec<Level>,
}

impl LevelSet {
    pub fn new(metadata: LevelMetadata, levels: Vec<Level>) -> Self {
        Self { metadata, levels }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Level> {
        self.levels.iter()
    }

    pub fn into_data(self) -> (LevelMetadata, Vec<Level>) {
        (self.metadata, self.levels)
    }
    /// Итератор только по состояниям (для тех, кому названия не нужны).
    pub fn states(&self) -> impl Iterator<Item = &State> {
        self.levels.iter().map(|l| &l.state)
    }
}
