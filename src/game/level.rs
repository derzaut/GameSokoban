use crate::game::state::{State, ErrorKind};
#[cfg(test)]
const LEVEL1: &str = r#"#######
#     #
# @$. #
#     #
#######"#;

#[cfg(test)]
const BAD_LEVEL: &str = r#"#######
#     #
#  $. #
#  .  #
#######"#;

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

/// Разбивает текст на уровни по пустым строкам.
pub fn parse_levels(text: &str) -> Result<Vec<State>, LevelError> {
    // Разделяем по одной или нескольким пустым строкам
    let mut levels_raw: Vec<String> = Vec::new();
    let mut current = String::new();

    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                levels_raw.push(std::mem::take(&mut current));
            }
        } else {
            current.push_str(line);
            current.push('\n');
        }
    }
    if !current.is_empty() {
        levels_raw.push(current);
    }

    let mut states = Vec::with_capacity(levels_raw.len());
    for (idx, raw) in levels_raw.iter().enumerate() {
        let st = State::parse(raw).map_err(|kind| LevelError {
            level_index: idx + 1,
            kind,
        })?;
        states.push(st);
    }
    Ok(states)
}
pub struct LevelIter<'a> {
    lines: std::str::Lines<'a>,
    index: usize,          // номер уровня (1-based)
    pending: Option<String>,
}

impl<'a> LevelIter<'a> {
    pub fn new(text: &'a str) -> Self {
        Self { lines: text.lines(), index: 0, pending: None }
    }
}

impl<'a> Iterator for LevelIter<'a> {
    type Item = Result<State, LevelError>;

    fn next(&mut self) -> Option<Self::Item> {
        // собираем следующий непустой блок
        let mut block = self.pending.take().unwrap_or_default();
        loop {
            match self.lines.next() {
                None => break,
                Some(line) if line.trim().is_empty() => {
                    if !block.is_empty() { break; }
                }
                Some(line) => {
                    block.push_str(line);
                    block.push('\n');
                }
            }
        }
        if block.is_empty() { return None; }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_good_level() {
        let levels = parse_levels(LEVEL1).unwrap();
        assert_eq!(levels.len(), 1);
    }

    #[test]
    fn rejects_bad_level() {
        assert!(parse_levels(BAD_LEVEL).is_err());
    }
}
