// src/game/xml.rs
// Разбор XML-файла с уровнями

use quick_xml::Reader;
use quick_xml::errors::Error as XmlError;
use quick_xml::events::Event;

use crate::game::level::{Level, LevelError, LevelMetadata, LevelSet};
use crate::game::state::State;

#[derive(Clone, Copy, PartialEq)]
enum MetaTag {
    Title,
    Description,
    Email,
    Author,
}

/// 1-based порядковый номер в файле (не Id)
#[derive(Debug)]
pub enum ParseXmlError {
    Xml(XmlError),
    Level(LevelError),
    LevelMismatch {
        level_index: usize,
        level_id: Option<String>,
        name: String,
        current: usize,
        expected: usize,
    },
}

impl std::fmt::Display for ParseXmlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseXmlError::Xml(e) => write!(f, "Ошибка структуры XML: {e}"),
            ParseXmlError::Level(e) => write!(f, "{e}"),
            ParseXmlError::LevelMismatch {
                level_index,
                level_id,
                name,
                current,
                expected,
            } => {
                let suffix = match level_id {
                    Some(id) => format!(" (Id={id})"),
                    None => String::new(),
                };
                write!(
                    f,
                    "уровень #{level_index}{suffix} ({name}): размер {current} != {expected}"
                )
            }
        }
    }
}

impl std::error::Error for ParseXmlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ParseXmlError::Xml(e) => Some(e),
            ParseXmlError::Level(e) => Some(e),
            ParseXmlError::LevelMismatch { .. } => None,
        }
    }
}

impl PartialEq for ParseXmlError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (ParseXmlError::Xml(a), ParseXmlError::Xml(b)) => {
                // quick_xml::Error не PartialEq — сравниваем по Display.
                // Для тестов этого достаточно: одинаковые ошибки дают одинаковую строку.
                a.to_string() == b.to_string()
            }
            (ParseXmlError::Level(a), ParseXmlError::Level(b)) => a == b,
            (
                ParseXmlError::LevelMismatch {
                    level_index: li1,
                    level_id: lid1,
                    name: n1,
                    current: c1,
                    expected: e1,
                },
                ParseXmlError::LevelMismatch {
                    level_index: li2,
                    level_id: lid2,
                    name: n2,
                    current: c2,
                    expected: e2,
                },
            ) => li1 == li2 && lid1 == lid2 && n1 == n2 && c1 == c2 && e1 == e2,
            _ => false,
        }
    }
}

impl From<LevelError> for ParseXmlError {
    fn from(e: LevelError) -> Self {
        ParseXmlError::Level(e)
    }
}

impl From<XmlError> for ParseXmlError {
    fn from(e: XmlError) -> Self {
        ParseXmlError::Xml(e)
    }
}

/// Один проход по XML. Собирает метаданные и уровни в `set`,
/// все ошибки — в `errors`. Не останавливается на первой ошибке.
fn scan_xml(text: &str, set: &mut LevelSet, errors: &mut Vec<ParseXmlError>) {
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(false);

    let mut index = 0usize;

    // состояние «внутри <Level>»
    let mut in_level = false;
    let mut declared_width: Option<usize> = None;
    let mut declared_height: Option<usize> = None;
    let mut level_id: Option<String> = None;
    let mut lines: Vec<String> = Vec::new();
    let mut in_l = false;
    let mut current_l = String::new();

    // состояние «внутри <Title>/<Description>/<Email>/<Author>»
    let mut current_tag: Option<MetaTag> = None;

    // true, если текущий уровень уже «сломан» (например, State::parse вернул ошибку).
    // Нужно, чтобы не пытаться добавить его в set.levels в Event::End(Level).
    let mut level_failed = false;

    loop {
        match reader.read_event() {
            // XmlError фатален: продолжать чтение потока бессмысленно.
            // Складываем ошибку и выходим из цикла.
            Err(e) => {
                errors.push(ParseXmlError::Xml(e));
                return;
            }
            Ok(Event::Eof) => break,

            Ok(Event::Start(e)) => {
                let name = e.name();
                match name.as_ref() {
                    b"Title" => current_tag = Some(MetaTag::Title),
                    b"Description" => current_tag = Some(MetaTag::Description),
                    b"Email" => current_tag = Some(MetaTag::Email),
                    b"Author" => current_tag = Some(MetaTag::Author),
                    b"Level" => {
                        in_level = true;
                        level_failed = false;
                        index += 1;
                        declared_width = None;
                        declared_height = None;
                        level_id = None;
                        lines.clear();
                        for attr in e.attributes().flatten() {
                            let key = attr.key.as_ref();
                            let val = attr.unescape_value().unwrap_or_default();
                            match key {
                                b"Width" => declared_width = val.parse().ok(),
                                b"Height" => declared_height = val.parse().ok(),
                                b"Id" => level_id = Some(val.into_owned()),
                                _ => {}
                            }
                        }
                    }
                    b"L" if in_level => {
                        in_l = true;
                        current_l.clear();
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(t)) if in_l => match t.unescape() {
                Ok(s) => current_l.push_str(&s),
                Err(e) => errors.push(ParseXmlError::Xml(e)),
            },
            Ok(Event::Text(t)) if current_tag.is_some() => match t.unescape() {
                Ok(s) => {
                    let text = s.into_owned();
                    match current_tag.unwrap() {
                        MetaTag::Title => set.metadata.insert("Title", text),
                        MetaTag::Description => set.metadata.insert("Description", text),
                        MetaTag::Email => set.metadata.insert("Email", text),
                        MetaTag::Author => set.metadata.insert("Author", text),
                    }
                }
                Err(e) => errors.push(ParseXmlError::Xml(e)),
            },
            Ok(Event::End(e)) => match e.name().as_ref() {
                b"Title" | b"Description" | b"Email" | b"Author" => {
                    current_tag = None;
                }
                b"L" if in_l => {
                    in_l = false;
                    lines.push(std::mem::take(&mut current_l));
                }
                b"Level" if in_level => {
                    in_level = false;

                    // 1) сверка с объявленными размерами
                    if let Some(h) = declared_height
                        && h != lines.len()
                    {
                        errors.push(ParseXmlError::LevelMismatch {
                            level_index: index,
                            level_id: level_id.clone(),
                            name: "height".into(),
                            current: lines.len(),
                            expected: h,
                        });
                        level_failed = true;
                    }
                    let max_w = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
                    if let Some(w) = declared_width
                        && w != max_w
                    {
                        errors.push(ParseXmlError::LevelMismatch {
                            level_index: index,
                            level_id: level_id.clone(),
                            name: "width".into(),
                            current: max_w,
                            expected: w,
                        });
                        level_failed = true;
                    }

                    // 2) State::parse
                    let block = lines.join("\n");
                    match State::parse(&block) {
                        Ok(state) => {
                            if !level_failed {
                                set.levels.push(Level::new(state, level_id.take()));
                            } else {
                                level_id = None;
                            }
                        }
                        Err(kind) => {
                            errors.push(ParseXmlError::Level(LevelError {
                                level_index: index,
                                kind,
                            }));
                            level_failed = true;
                        }
                    }
                }
                _ => {}
            },

            _ => {}
        }
    }
}

/// Один проход: возвращает и собранный набор, и все ошибки.
pub(crate) fn scan_xml_levels(text: &str) -> (LevelSet, Vec<ParseXmlError>) {
    let mut set = LevelSet {
        metadata: LevelMetadata::new(),
        levels: Vec::new(),
    };
    let mut errors = Vec::new();
    scan_xml(text, &mut set, &mut errors);
    (set, errors)
}

pub(crate) fn parse_xml_levels(text: &str) -> Result<LevelSet, ParseXmlError> {
    let (set, errors) = scan_xml_levels(text);
    match errors.into_iter().next() {
        Some(e) => Err(e),
        None => Ok(set),
    }
}

#[cfg(test)]
pub(crate) fn validate_xml_levels(text: &str) -> Vec<ParseXmlError> {
    scan_xml_levels(text).1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    const XML_OK: &str = r#"<?xml version="1.0"?>
<SokobanLevels>
  <Title>Test</Title>
  <Description>Desc</Description>
  <Author>Author</Author>
  <Email>a@b.c</Email>
  <LevelCollection>
    <Level Id="1" Width="5" Height="5">
      <L>#####</L>
      <L>#   #</L>
      <L># @$#</L>
      <L>#  .#</L>
      <L>#####</L>
    </Level>
  </LevelCollection>
</SokobanLevels>"#;

    const XML_TWO_BAD: &str = r#"<?xml version="1.0"?>
<SokobanLevels>
  <LevelCollection>
    <Level Id="1" Width="5" Height="5">
      <L>#####</L>
      <L># @$#</L>
      <L>#  .#</L>
      <L>#####</L>
    </Level>
    <Level Id="2" Width="5" Height="5">
      <L>#####</L>
      <L># @X#</L>
      <L>#####</L>
    </Level>
  </LevelCollection>
</SokobanLevels>"#;

    const XML_HEIGHT_MISMATCH: &str = r#"<?xml version="1.0"?>
<SokobanLevels>
  <LevelCollection>
    <Level Id="1" Width="5" Height="5">
      <L>#####</L>
      <L># @$#</L>
      <L>#  .#</L>
      <L>#####</L>
    </Level>
  </LevelCollection>
</SokobanLevels>"#;

    const XML_WIDTH_MISMATCH: &str = r#"<?xml version="1.0"?>
<SokobanLevels>
  <LevelCollection>
    <Level Id="1" Width="10" Height="5">
      <L>#####</L>
      <L>#   #</L>
      <L># @$#</L>
      <L>#  .#</L>
      <L>#####</L>
    </Level>
  </LevelCollection>
</SokobanLevels>"#;

    // --- parse_xml_levels ---

    #[test]
    fn parses_ok() {
        let set = parse_xml_levels(XML_OK).unwrap();
        assert_eq!(set.metadata.title(), Some("Test"));
        assert_eq!(set.metadata.description(), Some("Desc"));
        assert_eq!(set.metadata.author(), Some("Author"));
        assert_eq!(set.metadata.email(), Some("a@b.c"));
        assert_eq!(set.levels.len(), 1);
    }

    #[test]
    fn parse_returns_first_error() {
        assert!(parse_xml_levels(XML_TWO_BAD).is_err());
    }

    // --- validate_xml_levels ---

    #[test]
    fn validate_collects_all_errors() {
        let errs = validate_xml_levels(XML_TWO_BAD);
        assert!(!errs.is_empty());

        let level_mismatch = errs
            .iter()
            .find(|e| matches!(e, ParseXmlError::LevelMismatch { name, .. } if name == "height"))
            .expect("должен быть LevelMismatch по height");
        assert!(level_mismatch.source().is_none());

        let level_err = errs
            .iter()
            .find(|e| matches!(e, ParseXmlError::Level(_)))
            .expect("должна быть Level-ошибка");
        assert!(level_err.source().is_some());
    }

    #[test]
    fn validate_ok_is_empty() {
        assert!(validate_xml_levels(XML_OK).is_empty());
    }

    #[test]
    fn validate_reports_height_mismatch() {
        let errs = validate_xml_levels(XML_HEIGHT_MISMATCH);
        assert_eq!(errs.len(), 1);
        match &errs[0] {
            ParseXmlError::LevelMismatch {
                level_index,
                level_id,
                name,
                current,
                expected,
            } => {
                assert_eq!(*level_index, 1);
                assert_eq!(level_id, &Some("1".into()));
                assert_eq!(name, "height");
                assert_eq!(*current, 4);
                assert_eq!(*expected, 5);
            }
            other => panic!("ожидали LevelMismatch, получили {other:?}"),
        }
        // LevelMismatch — без источника
        assert!(errs[0].source().is_none());
    }

    #[test]
    fn validate_reports_width_mismatch() {
        let errs = validate_xml_levels(XML_WIDTH_MISMATCH);
        assert_eq!(errs.len(), 1);
        match &errs[0] {
            ParseXmlError::LevelMismatch {
                name,
                current,
                expected,
                ..
            } => {
                assert_eq!(name, "width");
                assert_eq!(*current, 5);
                assert_eq!(*expected, 10);
            }
            other => panic!("ожидали LevelMismatch, получили {other:?}"),
        }
    }

    // --- scan_xml_levels ---

    #[test]
    fn scan_collects_levels_and_no_errors() {
        let (set, errors) = scan_xml_levels(XML_OK);
        assert_eq!(set.levels.len(), 1);
        assert!(errors.is_empty());
    }

    #[test]
    fn scan_collects_all_errors_and_valid_levels() {
        let (set, errors) = scan_xml_levels(XML_TWO_BAD);
        assert_eq!(errors.len(), 3);
        assert!(errors.iter().any(|e| matches!(e, ParseXmlError::Level(_))));
        assert!(
            errors
                .iter()
                .any(|e| matches!(e, ParseXmlError::LevelMismatch { .. }))
        );
        assert!(set.levels.is_empty())
    }

    #[test]
    fn scan_does_not_stop_on_error() {
        let (_, errors) = scan_xml_levels(XML_TWO_BAD);
        // ошибки есть и для уровня 1, и для уровня 2
        let has_level1 = errors.iter().any(|e| match e {
            ParseXmlError::LevelMismatch { level_index, .. } => *level_index == 1,
            ParseXmlError::Level(LevelError { level_index, .. }) => *level_index == 1,
            _ => false,
        });
        let has_level2 = errors.iter().any(|e| match e {
            ParseXmlError::LevelMismatch { level_index, .. } => *level_index == 2,
            ParseXmlError::Level(LevelError { level_index, .. }) => *level_index == 2,
            _ => false,
        });
        assert!(has_level1 && has_level2, "errors = {errors:?}");
    }

    #[test]
    fn parse_and_validate_agree_with_scan() {
        let (_, scan_errors) = scan_xml_levels(XML_TWO_BAD);
        let validate_errors = validate_xml_levels(XML_TWO_BAD);
        assert_eq!(scan_errors.len(), validate_errors.len());
    }

    // --- XML-структура ---

    #[test]
    fn broken_xml_yields_xml_error() {
        let text = "<?xml version=\"1.0\"?><SokobanLevels><Level></SokobanLevels>";
        let errs = validate_xml_levels(text);
        let xml_err = errs
            .iter()
            .find(|e| matches!(e, ParseXmlError::Xml(_)))
            .expect("должна быть Xml-ошибка");
        assert!(xml_err.source().is_some());
    }

    #[test]
    fn empty_xml_yields_no_levels() {
        let (set, errors) = scan_xml_levels("<?xml version=\"1.0\"?><SokobanLevels/>");
        assert!(set.levels.is_empty());
        assert!(errors.is_empty());
    }
    // --- согласованность scan / parse / validate ---

    #[test]
    fn scan_parse_validate_agree_on_valid_xml() {
        let (set, scan_errors) = scan_xml_levels(XML_OK);

        assert_eq!(set.levels.len(), 1);
        assert!(scan_errors.is_empty());

        let parsed = parse_xml_levels(XML_OK).unwrap();
        assert_eq!(parsed.levels.len(), set.levels.len());
        assert_eq!(parsed.metadata.title(), set.metadata.title());

        let validated = validate_xml_levels(XML_OK);
        assert!(validated.is_empty());
    }

    #[test]
    fn scan_parse_validate_agree_on_bad_xml() {
        let (set, scan_errors) = scan_xml_levels(XML_TWO_BAD);

        // scan: 0 валидных, ≥ 2 ошибок
        assert!(set.levels.is_empty());
        assert!(scan_errors.len() >= 2);

        // parse: первая ошибка из scan
        let parse_err = parse_xml_levels(XML_TWO_BAD).unwrap_err();
        assert_eq!(parse_err, scan_errors[0]);

        // validate: столько же ошибок, что scan
        let validated = validate_xml_levels(XML_TWO_BAD);
        assert_eq!(validated.len(), scan_errors.len());
    }

    #[test]
    fn scan_and_validate_return_same_errors_in_same_order() {
        let (_, scan_errors) = scan_xml_levels(XML_TWO_BAD);
        let validated = validate_xml_levels(XML_TWO_BAD);

        assert_eq!(scan_errors.len(), validated.len());
        for (a, b) in scan_errors.iter().zip(&validated) {
            assert_eq!(a, b);
        }
    }

    #[test]
    fn scan_parse_validate_agree_on_empty_xml() {
        let text = "<?xml version=\"1.0\"?><SokobanLevels/>";
        let (set, scan_errors) = scan_xml_levels(text);

        assert!(set.levels.is_empty());
        assert!(scan_errors.is_empty());

        let parsed = parse_xml_levels(text).unwrap();
        assert!(parsed.levels.is_empty());

        assert!(validate_xml_levels(text).is_empty());
    }

    #[test]
    fn parse_returns_first_error_from_scan() {
        // на битом XML parse возвращает первую из scan
        let (_, scan_errors) = scan_xml_levels(XML_TWO_BAD);
        let parse_err = parse_xml_levels(XML_TWO_BAD).unwrap_err();

        assert_eq!(parse_err, scan_errors[0]);
    }

    #[test]
    fn scan_metadata_matches_parse_metadata() {
        let (scan_set, _) = scan_xml_levels(XML_OK);
        let parsed = parse_xml_levels(XML_OK).unwrap();

        assert_eq!(scan_set.metadata.title(), parsed.metadata.title());
        assert_eq!(
            scan_set.metadata.description(),
            parsed.metadata.description()
        );
        assert_eq!(scan_set.metadata.author(), parsed.metadata.author());
        assert_eq!(scan_set.metadata.email(), parsed.metadata.email());
    }
}
