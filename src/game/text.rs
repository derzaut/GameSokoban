// src/game/text.rs
// Разбор TXT-файла с уровнями

use crate::game::level::{Level, LevelError, LevelMetadata, LevelSet};
use crate::game::state::State;

fn is_metadata_line(line: &str) -> bool {
    let t = line.trim_start();
    if t.is_empty() {
        return false;
    }
    // карта начинается с символа карты
    let first = t.chars().next().unwrap();
    if matches!(first, '#' | '.' | '$' | '*' | '@' | '+') {
        return false;
    }
    // метаданные содержат ':' и не содержат символов карты в начале
    t.contains(':')
}

/// Разбивает текст на шапку и тело карты.
fn split_header(text: &str) -> (LevelMetadata, &str) {
    let mut metadata = LevelMetadata::default();
    let mut last_key: Option<String> = None;
    let mut after_blank = false;
    let mut offset = 0;

    for line in text.split_inclusive('\n') {
        let t = line.trim_start();
        if t.is_empty() {
            after_blank = true;
            offset += line.len();
            continue;
        }
        // продолжение значения (многострочные метаданные)
        if !after_blank && (line.starts_with(' ') || line.starts_with('\t')) {
            let first = t.chars().next();
            let is_map_start = matches!(first, Some('#' | '.' | '$' | '*' | '@' | '+'));
            if !is_map_start {
                if let Some(ref key) = last_key {
                    metadata.append_to_value(key, t.trim_end());
                    offset += line.len();
                    continue;
                }
            }
        }
        if is_metadata_line(line) {
            if let Some((k, v)) = line.split_once(':') {
                let k = k.trim().to_string();
                metadata.insert(&k, v.trim());
                last_key = Some(k);
                after_blank = false;
            }
            offset += line.len();
            continue;
        }
        break; // первая строка карты
    }

    (metadata, &text[offset..])
}

/// Итератор по уровням.
pub struct LevelIter<'a> {
    lines: std::str::Lines<'a>,
    index: usize,
}

impl<'a> LevelIter<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            lines: text.lines(),
            index: 0,
        }
    }
}

impl<'a> Iterator for LevelIter<'a> {
    type Item = Result<Level, LevelError>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut block = String::new();
        let mut title: Option<String> = None;

        for line in self.lines.by_ref() {
            let trimmed = line.trim_start();
            if trimmed.is_empty() || is_metadata_line(line) {
                if !block.is_empty() {
                    // граница после карты: если это "Title: X",
                    // то X — название только что прочитанного уровня
                    if let Some(rest) = trimmed.strip_prefix("Title:") {
                        let t = rest.trim();
                        if !t.is_empty() {
                            title = Some(t.to_string());
                        }
                    }
                    break;
                }
                continue; // пустые/метаданные до начала карты — пропускаем
            }
            block.push_str(line);
            block.push('\n');
        }

        if block.is_empty() {
            return None;
        }

        self.index += 1;
        Some(
            State::parse(&block)
                .map(|state| Level::new(state, title))
                .map_err(|kind| LevelError {
                    level_index: self.index,
                    kind,
                }),
        )
    }
}

/// Ленивый парсер уровней.
#[cfg(test)]
pub fn parse_levels_iter(text: &str) -> LevelIter<'_> {
    LevelIter::new(split_header(text).1)
}

/// Один проход: возвращает и собранный набор, и все ошибки.
pub fn scan_plain_levels(text: &str) -> (LevelSet, Vec<LevelError>) {
    let (metadata, body) = split_header(text);
    let mut levels = Vec::new();
    let mut errors = Vec::new();
    for res in LevelIter::new(body) {
        match res {
            Ok(level) => levels.push(level),
            Err(e) => errors.push(e),
        }
    }
    (LevelSet { metadata, levels }, errors)
}

pub fn parse_plain_levels(text: &str) -> Result<LevelSet, LevelError> {
    let (set, errors) = scan_plain_levels(text);
    match errors.into_iter().next() {
        Some(e) => Err(e),
        None => Ok(set),
    }
}

#[cfg(test)]
pub fn validate_levels(text: &str) -> Vec<LevelError> {
    scan_plain_levels(text).1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::state::{StateError, TileError};

    const LEVEL1: &str = r#"#######
#     #
# @$. #
#     #
#######"#;

    const BAD_LEVEL: &str = r#"#######
#     #
# @$. #
#  .  #
#######"#;

    // --- parse_plain_levels / parse_levels ---

    #[test]
    fn parse_strips_bom_at_start() {
        let text = "\u{FEFF}#####\n#@$.#\n#####";
        let s = State::parse(text).unwrap();
        assert_eq!(s.width(), 5);
    }

    #[test]
    fn parses_good_level() {
        let set = parse_plain_levels(LEVEL1).unwrap();
        assert_eq!(set.levels.len(), 1);
        assert!(set.metadata.title().is_none());
    }

    #[test]
    fn rejects_bad_level() {
        assert!(parse_plain_levels(BAD_LEVEL).is_err());
    }

    #[test]
    fn rejects_box_goal_mismatch_with_details() {
        let err = parse_plain_levels(BAD_LEVEL).unwrap_err();
        assert!(matches!(
            err.kind,
            StateError::BoxGoalMismatch { boxes: 1, goals: 2 }
        ));
    }

    #[test]
    fn parses_multiple_levels() {
        let text = format!("{LEVEL1}\n\n{LEVEL1}");
        assert_eq!(parse_plain_levels(&text).unwrap().levels.len(), 2);
    }

    #[test]
    fn ignores_leading_and_trailing_blank_lines() {
        let text = format!("\n\n{LEVEL1}\n\n\n");
        assert_eq!(parse_plain_levels(&text).unwrap().levels.len(), 1);
    }

    #[test]
    fn empty_text_yields_no_levels() {
        assert!(parse_plain_levels("").unwrap().levels.is_empty());
        assert!(parse_plain_levels("   \n\n  \n").unwrap().levels.is_empty());
    }

    #[test]
    fn error_reports_1based_level_index() {
        let text = format!("{LEVEL1}\n\n{BAD_LEVEL}");
        let err = parse_plain_levels(&text).unwrap_err();
        assert_eq!(err.level_index, 2);
    }

    #[test]
    fn stops_at_first_error() {
        let text = format!("{LEVEL1}\n\n{BAD_LEVEL}\n\n{LEVEL1}");
        let err = parse_plain_levels(&text).unwrap_err();
        assert_eq!(err.level_index, 2);
    }

    #[test]
    fn level_error_display_contains_index_and_reason() {
        let err = parse_plain_levels(BAD_LEVEL).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("уровень #1"), "msg = {msg}");
        assert!(msg.contains("коробок"), "msg = {msg}");
    }

    // --- метаданные ---

    #[test]
    fn parses_metadata_from_header() {
        let text = "\
Title: My Levels
Description: A small collection
Author: John Doe
Email: john.doe@example.com

#######
#     #
# @$. #
#     #
#######";
        let set = parse_plain_levels(text).unwrap();
        assert_eq!(set.metadata.title(), Some("My Levels"));
        assert_eq!(set.metadata.description(), Some("A small collection"));
        assert_eq!(set.metadata.author(), Some("John Doe"));
        assert_eq!(set.metadata.email(), Some("john.doe@example.com"));
        assert_eq!(set.levels.len(), 1);
    }

    #[test]
    fn metadata_does_not_leak_into_level() {
        // шапка не должна попасть в блок первого уровня
        let text = "Title: X\n\n#######\n#     #\n# @$. #\n#     #\n#######";
        let set = parse_plain_levels(text).unwrap();
        assert_eq!(set.levels.len(), 1);
    }

    #[test]
    fn metadata_between_levels_does_not_break_parsing() {
        let text = format!("{LEVEL1}\n\nTitle: 2\n\n{LEVEL1}");
        let set = parse_plain_levels(&text).unwrap();
        assert_eq!(set.levels.len(), 2);
        // Title: 2 — разделитель, в метаданные не должен попасть
        assert!(set.metadata.title().is_none());
    }

    #[test]
    fn metadata_unknown_keys_are_preserved() {
        let text = "Title: X\nCopyright: Someone\n\n#######\n#     #\n# @$. #\n#     #\n#######";
        let set = parse_plain_levels(text).unwrap();
        assert_eq!(set.metadata.get("Copyright"), Some("Someone"));
    }

    #[test]
    fn title_after_map_becomes_level_title() {
        let text = "#####\n#@$.#\n#####\nTitle: First\n\n#####\n#@$.#\n#####\nTitle: Second";
        let set = parse_plain_levels(text).unwrap();
        assert_eq!(set.levels[0].title.as_deref(), Some("First"));
        assert_eq!(set.levels[1].title.as_deref(), Some("Second"));
    }

    // --- scan_plain_levels ---

    #[test]
    fn scan_collects_levels_and_no_errors() {
        let text = format!("{LEVEL1}\n\n{LEVEL1}");
        let (set, errors) = scan_plain_levels(&text);
        assert_eq!(set.levels.len(), 2);
        assert!(errors.is_empty());
    }

    #[test]
    fn scan_collects_all_errors_and_valid_levels() {
        let text = format!("{LEVEL1}\n\n{BAD_LEVEL}\n\n{BAD_LEVEL}");
        let (set, errors) = scan_plain_levels(&text);
        assert_eq!(set.levels.len(), 1); // только валидный
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0].level_index, 2);
        assert_eq!(errors[1].level_index, 3);
    }

    #[test]
    fn scan_does_not_stop_on_error() {
        let text = format!("{BAD_LEVEL}\n\n{LEVEL1}\n\n{BAD_LEVEL}");
        let (set, errors) = scan_plain_levels(&text);
        assert_eq!(set.levels.len(), 1);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn parse_and_validate_agree_with_scan() {
        let text = format!("{LEVEL1}\n\n{BAD_LEVEL}");
        let (set, errors) = scan_plain_levels(&text);
        assert_eq!(set.levels.len(), 1);
        assert_eq!(errors.len(), 1);

        let parsed = parse_plain_levels(&text).unwrap_err();
        assert_eq!(parsed.level_index, errors[0].level_index);

        let validated = validate_levels(&text);
        assert_eq!(validated.len(), errors.len());
    }

    // --- LevelIter ---

    #[test]
    fn iter_yields_levels_one_by_one() {
        let text = format!("{LEVEL1}\n\n{LEVEL1}");
        let mut it = parse_levels_iter(&text);
        assert!(it.next().unwrap().is_ok());
        assert!(it.next().unwrap().is_ok());
        assert!(it.next().is_none());
    }

    #[test]
    fn iter_continues_after_bad_level() {
        let text = format!("{BAD_LEVEL}\n\n{LEVEL1}");
        let mut it = parse_levels_iter(&text);
        assert!(it.next().unwrap().is_err());
        assert!(it.next().unwrap().is_ok());
        assert!(it.next().is_none());
    }

    #[test]
    fn iter_reports_1based_indexes() {
        let text = format!("{BAD_LEVEL}\n\n{BAD_LEVEL}");
        let mut it = parse_levels_iter(&text);
        assert_eq!(it.next().unwrap().unwrap_err().level_index, 1);
        assert_eq!(it.next().unwrap().unwrap_err().level_index, 2);
    }

    #[test]
    fn iter_on_empty_text_yields_nothing() {
        assert!(parse_levels_iter("").next().is_none());
        assert!(parse_levels_iter("  \n\n \n").next().is_none());
    }

    #[test]
    fn iter_handles_last_level_without_trailing_blank() {
        let text = format!("{LEVEL1}\n\n{LEVEL1}");
        let levels: Vec<_> = parse_levels_iter(&text).collect();
        assert_eq!(levels.len(), 2);
        assert!(levels.iter().all(|r| r.is_ok()));
    }

    #[test]
    fn split_header_extracts_metadata() {
        let (meta, body) = split_header("Title: X\n\n#######\n# @$. #\n#######");
        assert_eq!(meta.title(), Some("X"));
        assert!(body.starts_with("#######"));
    }

    // --- validate_levels ---

    #[test]
    fn validate_returns_empty_for_all_valid() {
        let text = format!("{LEVEL1}\n\n{LEVEL1}");
        assert!(validate_levels(&text).is_empty());
    }

    #[test]
    fn validate_returns_all_errors() {
        let text = format!("{LEVEL1}\n\n{BAD_LEVEL}\n\n{BAD_LEVEL}");
        let errs = validate_levels(&text);
        assert_eq!(errs.len(), 2);
        assert_eq!(errs[0].level_index, 2);
        assert_eq!(errs[1].level_index, 3);
    }

    #[test]
    fn validate_returns_empty_for_empty_text() {
        assert!(validate_levels("").is_empty());
    }

    #[test]
    fn validate_reports_invalid_char_with_position() {
        let text = "#####\n#@X.#\n#####";
        let errs = validate_levels(text);
        assert_eq!(errs.len(), 1);
        assert_eq!(
            errs[0].kind,
            StateError::Tile {
                error: TileError::InvalidChar('X'),
                row: 1,
                col: 2,
            }
        );
    }
}
