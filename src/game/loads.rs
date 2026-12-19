// src/game/loader.rs

use crate::game::level::{LevelError, LevelSet};
use crate::game::text::{parse_plain_levels, scan_plain_levels};
use crate::game::xml::{ParseXmlError, parse_xml_levels, scan_xml_levels};

#[derive(Debug, PartialEq)]
pub enum CheckError {
    Xml(ParseXmlError),
    Text(LevelError),
    NoLevels,
}

impl std::fmt::Display for CheckError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CheckError::Xml(e) => write!(f, "{e}"),
            CheckError::Text(e) => write!(f, "{e}"),
            CheckError::NoLevels => write!(f, "Файл не содержит уровней"),
        }
    }
}

impl std::error::Error for CheckError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CheckError::Xml(e) => Some(e),
            CheckError::Text(e) => Some(e),
            CheckError::NoLevels => None,
        }
    }
}

/// Отчёт о проверке уровня.
/// `level_count` — количество уровней в файле, если оно определено
/// `title` — заголовок уровня, если он определён
/// `errors` — ошибки, если они есть
#[derive(Debug)]
pub struct CheckReport {
    pub level_count: usize,
    pub title: Option<String>,
    pub errors: Vec<CheckError>,
}

impl CheckReport {
    pub fn is_ok(&self) -> bool {
        self.errors.is_empty()
    }
}

/// Снимает UTF-8 BOM, если он есть в начале строки.
/// `\u{FEFF}` не считается whitespace, поэтому `trim_start()` его не убирает.
fn strip_bom(text: &str) -> &str {
    text.strip_prefix('\u{FEFF}').unwrap_or(text)
}

/// Формат определяется по первому непробельному символу после BOM:
/// `<` — XML (с прологом `<?xml` или без него), иначе plain-text.
fn looks_like_xml(text: &str) -> bool {
    strip_bom(text).trim_start().starts_with('<')
}

pub fn check_levels_file(path: &str) -> Result<CheckReport, std::io::Error> {
    let text = std::fs::read_to_string(path)?;
    Ok(check_levels_from_str(&text))
}

pub fn check_levels_from_str(text: &str) -> CheckReport {
    let text = strip_bom(text);

    if text.trim().is_empty() {
        return CheckReport {
            level_count: 0,
            title: None,
            errors: vec![CheckError::NoLevels],
        };
    }

    let (set, errors): (LevelSet, Vec<CheckError>) = if looks_like_xml(text) {
        let (set, errs) = scan_xml_levels(text);
        (set, errs.into_iter().map(CheckError::Xml).collect())
    } else {
        let (set, errs) = scan_plain_levels(text);
        (set, errs.into_iter().map(CheckError::Text).collect())
    };

    let mut errors = errors;
    if set.levels.is_empty() && errors.is_empty() {
        errors.push(CheckError::NoLevels);
    }
    CheckReport {
        level_count: set.levels.len(),
        title: set.metadata.title().map(str::to_owned),
        errors,
    }
}

#[derive(Debug)]
pub enum LoadError {
    Io(std::io::Error),
    Plain(LevelError),
    Xml(ParseXmlError),
    NoLevels,
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Io(e) => write!(f, "Ошибка ввода-вывода: {}", e),
            LoadError::Plain(e) => write!(f, "Ошибка в разборе текстового файла уровней: {}", e),
            LoadError::Xml(e) => write!(f, "Ошибка в разборе XML-файла уровней: {}", e),
            LoadError::NoLevels => write!(f, "Файл не содержит уровней"),
        }
    }
}
impl std::error::Error for LoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LoadError::Io(e) => Some(e),
            LoadError::Plain(e) => Some(e),
            LoadError::Xml(e) => Some(e),
            LoadError::NoLevels => None,
        }
    }
}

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
/// Загружает уровни из строки.
pub fn load_levels_from_str(text: &str) -> Result<LevelSet, LoadError> {
    let text = strip_bom(text);
    let set = if looks_like_xml(text) {
        parse_xml_levels(text)?
    } else {
        parse_plain_levels(text)?
    };
    if set.levels.is_empty() {
        return Err(LoadError::NoLevels);
    }
    Ok(set)
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    #[test]
    fn xml_without_prolog_is_detected() {
        let xml = "<SokobanLevels><LevelCollection>\
            <Level Id=\"1\" Width=\"5\" Height=\"3\">\
            <L>#####</L><L>#@$.#</L><L>#####</L>\
            </Level></LevelCollection></SokobanLevels>";
        assert!(looks_like_xml(xml));
        let set = load_levels_from_str(xml).unwrap();
        assert_eq!(set.levels.len(), 1);
    }

    #[test]
    fn bom_is_stripped_for_xml() {
        let xml = "\u{FEFF}<?xml version=\"1.0\"?><SokobanLevels>\
<LevelCollection><Level Id=\"1\" Width=\"5\" Height=\"3\">\
<L>#####</L><L>#@$.#</L><L>#####</L>\
</Level></LevelCollection></SokobanLevels>"
            .to_string();
        let set = load_levels_from_str(&xml).unwrap();
        assert_eq!(set.levels.len(), 1);
    }

    #[test]
    fn bom_is_stripped_for_plain_text() {
        let text = "\u{FEFF}#######\n#     #\n# @$. #\n#     #\n#######";
        let set = load_levels_from_str(text).unwrap();
        assert_eq!(set.levels.len(), 1);
    }

    #[test]
    fn bom_only_file_is_empty() {
        // "\u{FEFF}" — не whitespace для trim(), но strip_bom даёт ""
        let text = strip_bom("\u{FEFF}");
        assert!(text.trim().is_empty());
    }

    #[test]
    fn plain_text_starting_with_metadata_is_not_xml() {
        let text = "Title: X\n\n#######\n#     #\n# @$. #\n#     #\n#######";
        assert!(!looks_like_xml(text));
    }
    #[test]
    fn load_rejects_empty_text() {
        let err = load_levels_from_str("").unwrap_err();
        assert!(matches!(err, LoadError::NoLevels));
        assert!(err.source().is_none());
    }

    #[test]
    fn load_rejects_whitespace_only() {
        let err = load_levels_from_str("   \n\n  \n").unwrap_err();
        assert!(matches!(err, LoadError::NoLevels));
        assert!(err.source().is_none());
    }

    #[test]
    fn load_rejects_xml_without_levels() {
        let xml = "<?xml version=\"1.0\"?><SokobanLevels/>";
        let err = load_levels_from_str(xml).unwrap_err();
        assert!(matches!(err, LoadError::NoLevels));
        assert!(err.source().is_none());
    }

    #[test]
    fn load_rejects_metadata_only_text() {
        let text = "Title: X\nAuthor: Y\n";
        let err = load_levels_from_str(text).unwrap_err();
        assert!(matches!(err, LoadError::NoLevels));
        assert!(err.source().is_none());
    }

    #[test]
    fn load_accepts_one_valid_level() {
        let text = "#####\n#@$.#\n#####";
        let set = load_levels_from_str(text).unwrap();
        assert_eq!(set.levels.len(), 1);
    }

    #[test]
    fn check_empty_file_reports_no_levels() {
        let report = check_levels_from_str("");
        assert!(!report.is_ok());
        assert_eq!(report.errors.len(), 1);
        assert!(matches!(report.errors[0], CheckError::NoLevels));
        assert!(report.errors[0].source().is_none());
        assert_eq!(report.level_count, 0);
    }

    #[test]
    fn check_xml_without_levels_reports_no_levels() {
        let xml = "<?xml version=\"1.0\"?><SokobanLevels/>";
        let report = check_levels_from_str(xml);
        assert!(!report.is_ok());
        assert!(matches!(report.errors.as_slice(), [CheckError::NoLevels]));
        assert_eq!(report.level_count, 0);
    }

    #[test]
    fn check_metadata_only_reports_no_levels() {
        let text = "Title: X\n\n";
        let report = check_levels_from_str(text);
        assert!(!report.is_ok());
        assert!(matches!(report.errors.as_slice(), [CheckError::NoLevels]));
    }

    #[test]
    fn check_does_not_duplicate_no_levels_when_parse_errors_present() {
        // битый XML: есть ошибка парсинга, уровней нет — NoLevels не добавляем
        let xml = "<?xml version=\"1.0\"?><SokobanLevels><Level><L>bad</L></Level></SokobanLevels>";
        let report = check_levels_from_str(xml);
        assert!(!report.is_ok());
        let xml_err = report
            .errors
            .iter()
            .find(|e| matches!(e, CheckError::Xml(_)))
            .expect("Должен быть CheckError::Xml");
        assert!(xml_err.source().is_some());
        assert!(
            !report
                .errors
                .iter()
                .any(|e| matches!(e, CheckError::NoLevels))
        );
    }
    #[test]
    fn load_rejects_bad_level_with_plain_error() {
        let err = load_levels_from_str("#####\n#@X.#\n#####").unwrap_err();
        assert!(matches!(err, LoadError::Plain(_)));
        assert!(err.source().is_some());
    }

    #[test]
    fn load_rejects_bad_xml_with_xml_error() {
        let xml = "<?xml version=\"1.0\"?><SokobanLevels><Level><L>bad</L></Level></SokobanLevels>";
        let err = load_levels_from_str(xml).unwrap_err();
        // примечание: битый XML с <Level> даёт LoadError::Xml
        assert!(matches!(err, LoadError::Xml(_)));
        assert!(err.source().is_some());
    }

    #[test]
    fn check_reports_parse_errors_and_no_levels_not_both() {
        // 2 битых уровня, 0 валидных → только ошибки парсинга
        let xml = r#"<?xml version="1.0"?>
<SokobanLevels>
  <LevelCollection>
    <Level Id="1" Width="5" Height="5"><L>#####</L><L>#@X#</L><L>#####</L></Level>
    <Level Id="2" Width="5" Height="5"><L>#####</L><L>#@X#</L><L>#####</L></Level>
  </LevelCollection>
</SokobanLevels>"#;
        let report = check_levels_from_str(xml);
        assert!(!report.is_ok());
        assert!(
            !report
                .errors
                .iter()
                .any(|e| matches!(e, CheckError::NoLevels))
        );
    }
    #[test]
    fn load_levels_from_chrysalis_collection_works() {
        let set = load_levels_from_str(include_str!("../tests/chrysalis_collection.txt")).unwrap();
        assert_eq!(set.levels.len(), 50);
        assert_eq!(set.metadata.title(), Some("Chrysalis Collection"));
        assert_eq!(
            set.metadata.description(),
            Some(
                "A collection of 50 puzzles taken from my creations in the members section of letslogic.com - roughly in order of publish date."
            )
        );
        assert_eq!(set.levels[0].title, Some("The Tap".to_string()));
        assert_eq!(set.levels[49].title, Some("Vomit".to_string()));
    }
    #[test]
    fn load_levels_from_banja_koviljaca() {
        let set = load_levels_from_str(include_str!("../tests/Banja_Koviljaca.txt")).unwrap();
        assert_eq!(set.levels.len(), 25);
        assert_eq!(set.metadata.title(), Some("Banja Koviljaca"));
        assert_eq!(
            set.metadata.description(),
            Some("Banja Koviljaca by Zivojin Trifunovic")
        );
        assert_eq!(set.levels[0].title, Some("1".to_string()));
        assert_eq!(set.levels[24].title, Some("25".to_string()));
    }
    #[test]
    fn check_bad_levels_reports_both_errors() {
        use crate::game::state::{StateError, TileError};

        let text = include_str!("../tests/bad_levels.txt");
        let report = check_levels_from_str(text);
        let err = &report.errors[0];
        assert!(err.source().is_some());
        assert_eq!(report.errors.len(), 2);
        assert_eq!(
            report.errors,
            vec![
                CheckError::Text(LevelError {
                    level_index: 2,
                    kind: StateError::Tile {
                        error: TileError::InvalidChar('h'),
                        row: 4,
                        col: 5,
                    }
                }),
                CheckError::Text(LevelError {
                    level_index: 4,
                    kind: StateError::BoxGoalMismatch { boxes: 2, goals: 3 },
                }),
            ]
        );
        assert_eq!(report.level_count, 2);
    }
}
