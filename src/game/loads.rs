// src/game/loader.rs

use crate::game::level::{LevelError, LevelSet};
use crate::game::text::{parse_plain_levels, scan_plain_levels};
use crate::game::xml::{ParseXmlError, parse_xml_levels, scan_xml_levels};

#[derive(Debug)]
pub enum CheckError {
    Xml(ParseXmlError),
    Text(LevelError),
}

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CheckError::Xml(e) => write!(f, "{e}"),
            CheckError::Text(e) => write!(f, "{e}"),
        }
    }
}

#[derive(Debug)]
pub struct CheckReport {
    pub level_count: Option<usize>,
    pub title: Option<String>,
    pub errors: Vec<CheckError>,
}

impl CheckReport {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}
fn looks_like_xml(text: &str) -> bool {
    text.trim_start().starts_with("<?xml")
}
pub fn check_levels_file(path: &str) -> Result<CheckReport, std::io::Error> {
    let text = std::fs::read_to_string(path)?;

    if text.trim().is_empty() {
        return Ok(CheckReport {
            level_count: None,
            title: None,
            errors: vec![], // «файл пуст» — не ошибка парсинга, а пустой файл;
        });
    }

    if looks_like_xml(&text) {
        let (set, errors) = scan_xml_levels(&text);
        Ok(CheckReport {
            level_count: Some(set.levels.len()),
            title: set.metadata.title().map(str::to_owned),
            errors: errors.into_iter().map(CheckError::Xml).collect(),
        })
    } else {
        let (set, errors) = scan_plain_levels(&text);
        Ok(CheckReport {
            level_count: Some(set.levels.len()),
            title: set.metadata.title().map(str::to_owned),
            errors: errors.into_iter().map(CheckError::Text).collect(),
        })
    }
}

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    Plain(LevelError),
    Xml(ParseXmlError),
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "Ошибка ввода-вывода: {}", e),
            LoadError::Plain(e) => write!(f, "Ошибка в разборе текстового файла уровней: {}", e),
            LoadError::Xml(e) => write!(f, "Ошибка в разборе XML-файла уровней: {}", e),
        }
    }
}
impl std::error::Error for LoadError {}

impl From<std::io::Error> for LoadError {
    fn from(e: std::io::Error) -> Self {
        LoadError::Io(e)
    }
}
impl From<LevelError> for LoadError {
    fn from(e: LevelError) -> Self {
        LoadError::Plain(e)
    }
}
impl From<ParseXmlError> for LoadError {
    fn from(e: ParseXmlError) -> Self {
        LoadError::Xml(e)
    }
}

/// Загружает уровни из файла, определяя формат по содержимому.
pub fn load_levels(path: &str) -> Result<LevelSet, LoadError> {
    let text = std::fs::read_to_string(path)?;
    load_levels_from_str(&text)
}

pub fn load_levels_from_str(text: &str) -> Result<LevelSet, LoadError> {
    if looks_like_xml(&text) {
        Ok(parse_xml_levels(text)?)
    } else {
        Ok(parse_plain_levels(text)?)
    }
}
