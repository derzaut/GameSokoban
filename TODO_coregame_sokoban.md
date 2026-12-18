# TODO

## P0 — Парсер plain-text под `chrysalis_collection.txt`

В файле две вещи, которых парсер не умеет:
1. **Многострочные метаданные** — `Description:` продолжается на следующей
   строке с отступом:

```text
Description: A collection of 50 puzzles taken from my creations in the members section of
             letslogic.com - roughly in order of publish date.
```

2. **Названия уровней** — после карты идёт `Title: The Tap` / `Title: Red Cross`
   и т.д. Это название **закончившегося** уровня, а не следующего.

### 1.1. `Level` и `LevelMetadata::append_to_value` (level.rs)

- [ ] Добавить тип `Level { state: State, title: Option<String> }`
- [ ] `Level::new`, `Level::title()`
- [ ] Изменить `LevelSet.levels: Vec<State>` → `Vec<Level>`
- [ ] Добавить `LevelSet::states() -> impl Iterator<Item = &State>` (для рендера)
- [ ] В `LevelMetadata`:

```rust
pub fn append_to_value(&mut self, key: &str, addition: &str)
```

  — дописывает через пробел к существующему значению; если ключа нет — вставляет.

### 1.2. Многострочная шапка в `parse_header` (text.rs)

- [ ] Отслеживать `last_key: Option<String>` и `after_blank: bool`
- [ ] Строка с отступом **и** без пустой строки перед ней — продолжение
  значения `last_key`, а не карта (важно: карта может начинаться с отступов,
  как в `Banja_Koviljaca.txt` уровень 4 — `  #########`; после пустой строки
  отступ уже считается картой, не продолжением)
- [ ] При пустой строке ставить `after_blank = true`; при новой метаданной
  или строке карты — сбрасывать

### 1.3. Извлечение `Title:` как названия уровня (text.rs)

- [ ] `LevelIter::Item = Result<Level, LevelError>`
- [ ] При достижении границы после непустого `block`:
  - если `trimmed.strip_prefix("Title:")` → `title = Some(rest.trim().to_string())`
- [ ] `State::parse(&block).map(|s| Level::new(s, title))`
- [ ] Обновить `scan_plain_levels` / `parse_plain_levels` / `parse_levels`
  под `Vec<Level>` (сигнатуры `LevelSet` не меняются — там уже `Vec<Level>`)

### 1.4. XML: читать `Id` как название (xml.rs)

- [ ] В `Event::Start(Level)` читать `b"Id" => level_id = Some(val.into_owned())`
- [ ] Поле `level_id: Option<String>` в состоянии цикла
- [ ] В `Event::End(Level)`: `set.levels.push(Level::new(state, level_id.take()))`
- [ ] `LevelMismatch` — использовать `Id` в сообщении, если он есть
  (сейчас `level_index` — порядковый номер; `Id` теряется)

### 1.5. Потребители

- [ ] `console/mod.rs`: `for (i, level) in set.levels.into_iter().enumerate()`,
      имя уровня — `level.title` или `format!("Уровень {}", i + 1)`
- [ ] `gui/mod.rs`: `GuiApp.levels: Vec<Level>`, показывать `title` текущего
- [ ] `loads.rs`: `CheckReport` — можно добавить `level_titles: Vec<Option<String>>`
      (опционально)

### 1.6. Тесты

- [ ] `chrysalis_collection.txt`: 50 уровней, `title() == Some("Chrysalis Collection")`,
      `description().unwrap().contains("letslogic.com")`,
      `levels[0].title == Some("The Tap")`, `levels[49].title == Some("Vomit")`
- [ ] `Banja_Koviljaca.txt`: 25 уровней, названия `"1".."25"`
- [ ] Многострочный `Description` склеен в одну строку через пробел
- [ ] Карта с ведущими пробелами после пустой строки не считается продолжением

---

## P1 — Структурные улучшения

### 2.1. Переименовать `ErrorKind` → `StateError`

`ErrorKind` — это не «вид ошибки» (как `std::io::ErrorKind`), а enum с данными.
Рядом с `LevelError::kind` читается как «kind of kind».

- [ ] `pub enum ErrorKind` → `pub enum StateError` (state.rs)
- [ ] `TileError` — оставить как есть
- [ ] Обновить все упоминания (`text.rs`, `xml.rs`, `level.rs`, `loads.rs`, тесты)
- [ ] `LevelError { kind: StateError }`

### 2.2. `source()` для ошибок

- [ ] `impl Error for ParseXmlError`:

```rust
fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
        ParseXmlError::Xml(e) => Some(e),
        ParseXmlError::Level(e) => Some(e),
        ParseXmlError::LevelMismatch { .. } => None,
    }
}
```

- [ ] `impl Error for LoadError` — `source()` для `Io`/`Plain`/`Xml`
- [ ] `impl Error for CheckError` — `source()` для `Xml`/`Text`
- [ ] `impl Error for GuiError` (бинарник) — `source()`

### 2.3. Facade-реэкспорт ошибок (не перенос!)

Ошибки остаются по модулям (`state.rs`, `level.rs`, `xml.rs`, `loads.rs`).
`errors.rs` в **библиотеке** — не делать. Но можно добавить реэкспорт:

- [ ] `src/game/errors.rs` (только `pub use`):

```rust
pub use crate::game::state::{ErrorKind, TileError};
pub use crate::game::level::LevelError;
pub use crate::game::xml::ParseXmlError;
pub use crate::game::loads::{LoadError, CheckError, CheckReport};
```

- [ ] `pub mod errors;` в `game/mod.rs`
- [ ] Внешний код может писать `use sokoban::game::errors::*;`

`gui/errors.rs` — оставить как есть: это граница крейта, там агрегация уместна.

### 2.4. Документация `level_index`

- [ ] Doc-комментарий на `LevelError`:
  `level_index` — **1-based порядковый номер** уровня в файле (не `Id` из XML)
- [ ] Аналогично для `ParseXmlError::LevelMismatch.level_index`

### 2.5. `ParseXmlError::LevelMismatch` vs `LevelError`

Решить, оставлять ли `LevelMismatch` отдельным вариантом.

- [ ] Оставить как есть — он XML-специфичен (Width/Height — атрибуты),
      `ErrorKind` про состояние поля. Добавить комментарий, почему он отдельно.
- [ ] (Альтернатива) Завернуть в `LevelError { kind: StateError::SizeMismatch { .. } }` —
      но тогда `SizeMismatch` попадёт в `StateError`, где ему не место.

### 2.6. `GameSokoban` — вынести из `game/mod.rs`

- [ ] Перенести `GameSokoban` + его тесты в `game/play.rs` (или `game/session.rs`)
- [ ] `game/mod.rs` — только объявления модулей + реэкспорт:

```rust
pub mod level;
pub mod loads;
pub mod play;
pub mod state;
pub use play::GameSokoban;
```

### 2.7. `State::parse` → `FromStr` (опционально)

- [ ] `impl std::str::FromStr for State { type Err = StateError; ... }`
- [ ] Оставить `State::parse` как `pub(crate)` или открыть как `pub`
- [ ] Решить: нужен ли `State` в публичном API (сейчас — только через `LevelSet`)

---

## P2 — Мелочи и улучшения

### 3.1. `GameSokoban::reset()` — уже сделано

- [x] `State::overwrite_from(&self.initial)` — `copy_from_slice` без аллокации
- [x] `debug_assert_eq!(self.grid.len(), other.grid.len())`

### 3.2. `CheckReport`

- [ ] Опционально: добавить `metadata: LevelMetadata` целиком
      (сейчас только `title: Option<String>`)
- [ ] Опционально: `level_titles: Vec<Option<String>>` — показать,
      какие уровни есть в файле
- [ ] Пустой файл: сейчас `errors: vec![]` — это «не ошибка, а пустой файл».
      Решить: считать ли пустой файл ошибкой. Сейчас `--check` скажет
      «OK, уровней — 0». Можно добавить `CheckError::Empty` или
      отдельное поле `is_empty: bool`.

### 3.3. `LevelMetadata::summary()`

- [ ] Сейчас многострочный (`Key: value\nKey: value`). Проверить,
      где используется — если в заголовке окна/строке, сделать однострочный
      или использовать `title()`.

### 3.4. `LevelSet::into_data` / `data`

- [x] `into_data(self) -> (LevelMetadata, Vec<Level>)` — без клонирования
- [ ] Убедиться, что `data(&self)` (с клонированием) удалён или не используется
      в горячих путях

### 3.5. Тесты

- [ ] `scan_plain_levels` / `scan_xml_levels` — согласованы с `parse_*` / `validate_*`
- [ ] `LevelError::source()` возвращает `Some(&kind)`
- [ ] `ParseXmlError::source()` — цепочка
- [ ] `LoadError::source()` — цепочка
- [ ] `CheckReport::is_ok()` — на пустом файле (сейчас `true`)

### 3.6. Документация

- [ ] `README.md` — обновить раздел «Форматы файлов»:
      - многострочные метаданные
      - `Title: X` после карты = название уровня
- [ ] `--help` — добавить про названия уровней
- [ ] Doc-комментарии на публичных типах (`Level`, `LevelSet`, `LevelError`)

---

## Что НЕ делать

- **Не** складывать все ошибки в один `errors.rs` в библиотеке — ошибки
  живут рядом с тем, что их порождает. Только facade-реэкспорт.
- **Не** открывать `State::step` как `pub` — это сломает инвариант
  «история ходов в `GameSokoban`». `pub(crate)` — осознанно.
- **Не** делать `reset()` через `undo_step` всех ходов — O(moves) вместо O(1),
  и нагрузка на корректность `undo_step`. `overwrite_from` уже решает задачу.
- **Не** тащить `Context` из ggez в `GameSokoban` — логика и рендер разделены,
  `ctx` передаётся в `EventHandler`-методы.
- **Не** заменять `LevelError` на `ErrorKind` в `LevelIter` — `LevelError`
  несёт `level_index`, который `ErrorKind` не знает.
  
- **Не** ставить Anthropic или Claude в Copyright (c) — это неверно юридически.

- **Не** использовать логотип Anthropic — это их товарный знак.

- **Не** писать «Claude — соавтор» — ИИ не может быть соавтором в смысле copyright.