use crate::game::state::{ErrorKind, State};

#[derive(Debug)]
pub struct LevelError {
    pub level_index: usize,
    pub kind: ErrorKind,
}

impl std::fmt::Display for LevelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "уровень #{}: {}", self.level_index, self.kind)
    }
}

impl std::error::Error for LevelError {}

/// Итератор по уровням.
pub struct LevelIter<'a> {
    lines: std::str::Lines<'a>,
    index: usize, // номер уровня (1-based)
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
    type Item = Result<State, LevelError>;

    fn next(&mut self) -> Option<Self::Item> {
        // собираем следующий непустой блок
        let mut block = String::new();
        loop {
            match self.lines.next() {
                None => break,
                Some(line) if line.trim().is_empty() => {
                    if !block.is_empty() {
                        break;
                    }
                }
                Some(line) => {
                    block.push_str(line);
                    block.push('\n');
                }
            }
        }
        if block.is_empty() {
            return None;
        }

        self.index += 1;
        Some(State::parse(&block).map_err(|kind| LevelError {
            level_index: self.index,
            kind,
        }))
    }
}

/// Ленивый парсер уровней.
pub fn parse_levels_iter(text: &str) -> LevelIter<'_> {
    LevelIter::new(text)
}

/// Разбивает текст на уровни по пустым строкам.
pub fn parse_levels(text: &str) -> Result<Vec<State>, LevelError> {
    parse_levels_iter(text).collect()
}

/// Проверяет текст уровней и возвращает все найденные ошибки.
/// В отличие от `parse_levels`, не останавливается на первой.
pub fn validate_levels(text: &str) -> Vec<LevelError> {
    parse_levels_iter(text)
        .filter_map(|res| res.err())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)]
    const LEVEL1: &str = r#"#######
#     #
# @$. #
#     #
#######"#;
    #[cfg(test)]
    const BAD_LEVEL: &str = r#"#######
#     #
# @$. #
#  .  #
#######"#;

    // --- parse_levels ---

    #[test]
    fn parses_good_level() {
        let levels = parse_levels(LEVEL1).unwrap();
        assert_eq!(levels.len(), 1);
    }

    #[test]
    fn rejects_bad_level() {
        assert!(parse_levels(BAD_LEVEL).is_err());
    }

    #[test]
    fn rejects_box_goal_mismatch_with_details() {
        let err = parse_levels(BAD_LEVEL).unwrap_err();
        assert!(matches!(
            err.kind,
            ErrorKind::BoxGoalMismatch { boxes: 1, goals: 2 }
        ));
    }

    #[test]
    fn parses_multiple_levels() {
        let text = format!("{LEVEL1}\n\n{LEVEL1}");
        assert_eq!(parse_levels(&text).unwrap().len(), 2);
    }

    #[test]
    fn ignores_leading_and_trailing_blank_lines() {
        let text = format!("\n\n{LEVEL1}\n\n\n");
        assert_eq!(parse_levels(&text).unwrap().len(), 1);
    }

    #[test]
    fn empty_text_yields_no_levels() {
        assert!(parse_levels("").unwrap().is_empty());
        assert!(parse_levels("   \n\n  \n").unwrap().is_empty());
    }

    #[test]
    fn error_reports_1based_level_index() {
        let text = format!("{LEVEL1}\n\n{BAD_LEVEL}");
        let err = parse_levels(&text).unwrap_err();
        assert_eq!(err.level_index, 2);
    }

    #[test]
    fn stops_at_first_error() {
        let text = format!("{LEVEL1}\n\n{BAD_LEVEL}\n\n{LEVEL1}");
        let err = parse_levels(&text).unwrap_err();
        assert_eq!(err.level_index, 2);
    }

    #[test]
    fn level_error_display_contains_index_and_reason() {
        let err = parse_levels(BAD_LEVEL).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("уровень #1"), "msg = {msg}");
        assert!(msg.contains("коробок"), "msg = {msg}");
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

    // --- согласованность API ---

    #[test]
    fn parse_levels_matches_iter_on_success() {
        let text = format!("{LEVEL1}\n\n{LEVEL1}");
        let v = parse_levels(&text).unwrap();
        let it: Result<Vec<_>, _> = parse_levels_iter(&text).collect();
        let it = it.unwrap();
        assert_eq!(v.len(), it.len());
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
        // пустой текст — нет уровней, нет ошибок парсинга
        assert!(validate_levels("").is_empty());
    }

    #[test]
    fn validate_reports_invalid_char_with_position() {
        let text = "#####\n#@X.#\n#####";
        let errs = validate_levels(text);
        assert_eq!(errs.len(), 1);
        assert!(matches!(
            errs[0].kind,
            ErrorKind::InvalidChar {
                row: 1,
                col: 2,
                ch: 'X',
            }
        ));
    }
}
