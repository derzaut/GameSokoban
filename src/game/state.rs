// src/game/state.rs
use super::play::HistoryStep;
#[derive(Debug, PartialEq)]
pub enum TileError {
    InvalidChar(char),
}

impl std::fmt::Display for TileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TileError::InvalidChar(c) => write!(f, "неизвестный символ '{c}'"),
        }
    }
}

impl std::error::Error for TileError {}
// Типы клеток поля. Это enum — аналог union'а вариантов,
// и вся игровая логика будет построена на match по ним.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Wall,
    Floor,
    Goal,
    Box,
    BoxOnGoal,
    Player,
    PlayerOnGoal,
}

impl Tile {
    fn from_char(c: char) -> Result<Tile, TileError> {
        Ok(match c {
            '#' => Tile::Wall,
            '.' => Tile::Goal,
            '$' => Tile::Box,
            '*' => Tile::BoxOnGoal,
            '@' => Tile::Player,
            '+' => Tile::PlayerOnGoal,
            ' ' => Tile::Floor,
            ch => return Err(TileError::InvalidChar(ch)),
        })
    }

    pub fn as_char(self) -> char {
        match self {
            Tile::Wall => '#',
            Tile::Floor => ' ',
            Tile::Goal => '.',
            Tile::Box => '$',
            Tile::BoxOnGoal => '*',
            Tile::Player => '@',
            Tile::PlayerOnGoal => '+',
        }
    }

    pub fn is_goal(self) -> bool {
        matches!(self, Tile::Goal | Tile::BoxOnGoal | Tile::PlayerOnGoal)
    }

    pub fn is_box(self) -> bool {
        matches!(self, Tile::Box | Tile::BoxOnGoal)
    }
    pub fn is_player(self) -> bool {
        matches!(self, Tile::Player | Tile::PlayerOnGoal)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn delta(self) -> (isize, isize) {
        match self {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }
    pub fn opposite(self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
    pub fn from_char(c: char) -> Option<Direction> {
        match c {
            'a' | 'A' | 'ф' | 'Ф' => Some(Direction::Left),
            'd' | 'D' | 'в' | 'В' => Some(Direction::Right),
            'w' | 'W' | 'ц' | 'Ц' => Some(Direction::Up),
            's' | 'S' | 'ы' | 'Ы' => Some(Direction::Down),
            _ => None,
        }
    }
    pub fn all_chars() -> &'static [char; 16] {
        &[
            'a', 'A', 'ф', 'Ф', 'd', 'D', 'в', 'В', 'w', 'W', 'ц', 'Ц', 's', 'S', 'ы', 'Ы',
        ]
    }

    pub fn name_ru(self) -> &'static str {
        match self {
            Direction::Up => "вверх",
            Direction::Down => "вниз",
            Direction::Left => "влево",
            Direction::Right => "вправо",
        }
    }
}
#[derive(Debug, PartialEq)]
pub enum StateError {
    NoPlayer,
    MultiplePlayers {
        count: usize,
    },
    NoBoxes,
    BoxGoalMismatch {
        boxes: usize,
        goals: usize,
    },
    Tile {
        error: TileError,
        row: usize,
        col: usize,
    },
}

impl std::fmt::Display for StateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            StateError::NoPlayer => write!(f, "нет игрока (@ или +)"),
            StateError::MultiplePlayers { count } => write!(f, "игроков {count}, нужен один"),
            StateError::NoBoxes => write!(f, "нет коробок"),
            StateError::BoxGoalMismatch { boxes, goals } => {
                write!(f, "коробок {boxes}, целей {goals} — не совпадает")
            }
            StateError::Tile { error, row, col } => {
                write!(f, "строка {row}, столбец {col}: {error}",)
            }
        }
    }
}

impl std::error::Error for StateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StateError::Tile { error, .. } => Some(error),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryStep {
    pub dir: Direction,
    pub pushed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    /// Ход невозможен: стена, коробка за коробкой или край поля.
    /// Состояние не изменилось.
    Blocked,
    /// Игрок сдвинулся. `pushed == true`, если при этом толкнул коробку.
    Moved { pushed: bool },
}

impl StepOutcome {
    pub fn moved(self) -> bool {
        matches!(self, StepOutcome::Moved { .. })
    }
    pub fn pushed(self) -> bool {
        matches!(self, StepOutcome::Moved { pushed: true })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    grid: Vec<Tile>,
    width: usize,
    height: usize,
    player: (usize, usize),
    boxes_off_goal: usize,
    boxes_total: usize,
}

impl State {
    pub(crate) fn parse(text: &str) -> Result<State, StateError> {
        let text = text.strip_prefix('\u{FEFF}').unwrap_or(text);
        let lines: Vec<&str> = text.lines().collect();
        if lines.is_empty() {
            return Err(StateError::NoPlayer);
        }

        // ширина = максимум по всем строкам (ведущие/хвостовые пробелы значимы)
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let height = lines.len();

        let mut grid = Vec::with_capacity(width * height);
        let mut player: Option<(usize, usize)> = None;
        let mut player_count = 0;
        let mut box_count = 0;
        let mut boxes_off_goal = 0;
        let mut goal_count = 0;

        for (row, line) in lines.iter().enumerate() {
            let mut col = 0;
            for ch in line.chars() {
                let tile =
                    Tile::from_char(ch).map_err(|error| StateError::Tile { error, row, col })?;
                if ch == '$' || ch == '*' {
                    box_count += 1;
                }
                if ch == '$' {
                    boxes_off_goal += 1;
                }
                if ch == '@' || ch == '+' {
                    player = Some((row, col));
                    player_count += 1;
                }
                if ch == '.' || ch == '*' || ch == '+' {
                    goal_count += 1;
                }
                grid.push(tile);
                col += 1;
            }
            // паддинг справа пробелами (Floor)
            for _ in col..width {
                grid.push(Tile::Floor);
            }
        }

        if box_count == 0 {
            return Err(StateError::NoBoxes);
        } else if box_count != goal_count {
            return Err(StateError::BoxGoalMismatch {
                boxes: box_count,
                goals: goal_count,
            });
        }
        let player = match player {
            None => return Err(StateError::NoPlayer),
            Some(_) if player_count > 1 => {
                return Err(StateError::MultiplePlayers {
                    count: player_count,
                });
            }
            Some(p) => p,
        };
        Ok(State {
            grid,
            width,
            height,
            player,
            boxes_off_goal,
            boxes_total: box_count,
        })
    }

    // Безопасное обращение по координатам: за границей поля — None.
    // Это как раз Option в действии: выход за край = нет клетки.
    fn get(&self, r: isize, c: isize) -> Option<Tile> {
        if r < 0 || c < 0 || r >= self.height as isize || c >= self.width as isize {
            return None;
        }
        Some(self.grid[r as usize * self.width + c as usize])
    }

    fn set(&mut self, r: usize, c: usize, t: Tile) {
        self.grid[r * self.width + c] = t;
    }

    pub fn row(&self, r: usize) -> &[Tile] {
        &self.grid[r * self.width..(r + 1) * self.width]
    }

    /// Клетка по координатам; None за границами.
    pub fn tile_at(&self, row: usize, col: usize) -> Option<Tile> {
        if row >= self.height || col >= self.width {
            return None;
        }
        Some(self.grid[row * self.width + col])
    }

    // Один шаг. Возвращает StepOutcome, который говорит о результате.
    // Сердце игры: если впереди коробка — смотрим клетку ЗА ней.
    pub(crate) fn step(&mut self, d: Direction) -> StepOutcome {
        let (dr, dc) = d.delta();
        let (pr, pc) = (self.player.0 as isize, self.player.1 as isize);
        let (tr, tc) = (pr + dr, pc + dc);

        let target = match self.get(tr, tc) {
            Some(t) => t,
            None => return StepOutcome::Blocked, // край поля
        };

        let leave_here = if self.get(pr, pc) == Some(Tile::PlayerOnGoal) {
            Tile::Goal
        } else {
            Tile::Floor
        };

        match target {
            Tile::Wall => StepOutcome::Blocked,
            Tile::Box | Tile::BoxOnGoal => {
                let (br, bc) = (tr + dr, tc + dc);
                let behind = self.get(br, bc);
                match behind {
                    Some(Tile::Floor) | Some(Tile::Goal) => {
                        let was_on_goal = target == Tile::BoxOnGoal;
                        let will_be_on_goal = behind == Some(Tile::Goal);
                        match (was_on_goal, will_be_on_goal) {
                            (false, true) => self.boxes_off_goal -= 1, // коробка встала на цель
                            (true, false) => self.boxes_off_goal += 1, // коробка ушла с цели
                            _ => {}
                        }
                        let box_new = if behind == Some(Tile::Goal) {
                            Tile::BoxOnGoal
                        } else {
                            Tile::Box
                        };
                        let under = if target == Tile::BoxOnGoal {
                            Tile::Goal
                        } else {
                            Tile::Floor
                        };
                        let stand = if under == Tile::Goal {
                            Tile::PlayerOnGoal
                        } else {
                            Tile::Player
                        };

                        self.set(br as usize, bc as usize, box_new);
                        self.set(tr as usize, tc as usize, stand);
                        self.set(pr as usize, pc as usize, leave_here);
                        self.player = (tr as usize, tc as usize);
                        StepOutcome::Moved { pushed: true }
                    }
                    _ => StepOutcome::Blocked, // за коробкой стена/коробка
                }
            }
            Tile::Floor | Tile::Goal => {
                self.set(
                    tr as usize,
                    tc as usize,
                    if target == Tile::Goal {
                        Tile::PlayerOnGoal
                    } else {
                        Tile::Player
                    },
                );
                self.set(pr as usize, pc as usize, leave_here);
                self.player = (tr as usize, tc as usize);
                StepOutcome::Moved { pushed: false }
            }
            Tile::Player | Tile::PlayerOnGoal => {
                unreachable!("встречен второй игрок: инвариант «один игрок» нарушен")
            }
        }
    }

    // Отмена хода. Принимает последний ход и флаг, была ли толкнута коробка.
    pub(crate) fn undo_step(&mut self, history_step: &HistoryStep) {
        let d = history_step.dir;
        let pushed = history_step.pushed;
        let (dr, dc) = d.delta();
        let (tr, tc) = (self.player.0 as isize, self.player.1 as isize);
        let (pr, pc) = (tr - dr, tc - dc);
        let return_to = self.get(pr, pc);
        match return_to {
            Some(Tile::Floor) => {
                self.set(pr as usize, pc as usize, Tile::Player);
            }
            Some(Tile::Goal) => {
                self.set(pr as usize, pc as usize, Tile::PlayerOnGoal);
            }
            other => debug_assert!(
                false,
                "undo_step: под возвращающимся игроком ожидался Floor/Goal, получено {other:?}"
            ),
        }
        let from = self.get(tr, tc);
        match from {
            Some(Tile::PlayerOnGoal) => {
                if pushed {
                    self.set(tr as usize, tc as usize, Tile::BoxOnGoal)
                } else {
                    self.set(tr as usize, tc as usize, Tile::Goal)
                }
            }
            Some(Tile::Player) => {
                if pushed {
                    self.set(tr as usize, tc as usize, Tile::Box)
                } else {
                    self.set(tr as usize, tc as usize, Tile::Floor)
                }
            }
            other => debug_assert!(
                false,
                "undo_step: под игроком ожидался Player/PlayerOnGoal, получено {other:?}"
            ),
        }
        if pushed {
            let (br, bc) = (tr + dr, tc + dc);
            let box_tile = self.get(br, bc);
            let was_on_goal = box_tile == Some(Tile::BoxOnGoal);
            let will_be_on_goal = from == Some(Tile::PlayerOnGoal);
            match (was_on_goal, will_be_on_goal) {
                (false, true) => self.boxes_off_goal -= 1,
                (true, false) => self.boxes_off_goal += 1,
                _ => {}
            };
            match box_tile {
                Some(Tile::Box) => {
                    self.set(br as usize, bc as usize, Tile::Floor);
                }
                Some(Tile::BoxOnGoal) => {
                    self.set(br as usize, bc as usize, Tile::Goal);
                }
                other => debug_assert!(
                    false,
                    "undo_step: за игроком ожидался Box/BoxOnGoal, получено {other:?}"
                ),
            }
        }
        self.player = (pr as usize, pc as usize);
    }

    // Победа: не осталось ни одной коробки мимо цели.
    pub fn is_solved(&self) -> bool {
        self.boxes_off_goal == 0
    }

    pub fn boxes_total(&self) -> usize {
        self.boxes_total
    }
    /// Количество коробок без цели.
    pub fn boxes_off_goal(&self) -> usize {
        self.boxes_off_goal
    }

    pub fn boxes_on_goal(&self) -> usize {
        debug_assert!(self.boxes_off_goal <= self.boxes_total);
        self.boxes_total - self.boxes_off_goal
    }

    pub fn is_box(&self, row: usize, col: usize) -> bool {
        self.tile_at(row, col).is_some_and(Tile::is_box)
    }

    pub fn is_goal(&self, row: usize, col: usize) -> bool {
        self.tile_at(row, col).is_some_and(Tile::is_goal)
    }

    pub fn is_player(&self, row: usize, col: usize) -> bool {
        self.tile_at(row, col).is_some_and(Tile::is_player)
    }
    // Получение всех клеток поля.
    pub fn tiles(&self) -> impl Iterator<Item = Tile> + '_ {
        self.grid.iter().copied()
    }
    /// Перебор клеток поля с координатами (row, col, Tile).
    pub fn cells(&self) -> impl Iterator<Item = (usize, usize, Tile)> + '_ {
        let w = self.width.max(1);
        self.grid
            .iter()
            .copied()
            .enumerate()
            .map(move |(i, t)| (i / w, i % w, t))
    }

    pub fn boxes(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        let w = self.width.max(1);
        self.grid
            .iter()
            .enumerate()
            .filter(|(_, t)| t.is_box())
            .map(move |(i, _)| (i / w, i % w))
    }

    /// Ширина/высота — часто нужны рендеру для отступов/центрирования.
    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }

    /// Позиция игрока — если рендер захочет подсветить.
    pub fn player(&self) -> (usize, usize) {
        self.player
    }

    /// Перезапись состояния из другого.
    /// Используется при рестарте уровня.
    pub(crate) fn overwrite_from(&mut self, other: &State) {
        debug_assert_eq!((self.width, self.height), (other.width, other.height));
        self.grid.copy_from_slice(&other.grid);
        self.width = other.width;
        self.height = other.height;
        self.player = other.player;
        self.boxes_off_goal = other.boxes_off_goal;
        self.boxes_total = other.boxes_total;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    #[test]
    fn walk_into_floor_moves_without_push() {
        let mut s = State::parse(include_str!("../tests/01.txt")).unwrap();
        assert_eq!(
            s.step(Direction::Right),
            StepOutcome::Moved { pushed: false }
        );
    }

    #[test]
    fn push_box_into_floor() {
        let mut s = State::parse(include_str!("../tests/02.txt")).unwrap();
        assert_eq!(
            s.step(Direction::Right),
            StepOutcome::Moved { pushed: true }
        );
        // и коробка реально сдвинулась:
        assert_eq!(s.get(2, 4), Some(Tile::Box));
    }

    #[test]
    fn push_box_into_wall_is_blocked() {
        let mut s = State::parse(include_str!("../tests/03.txt")).unwrap();
        assert_eq!(s.step(Direction::Right), StepOutcome::Blocked);
    }

    #[test]
    fn walk_into_wall_is_blocked() {
        let mut s = State::parse(include_str!("../tests/04.txt")).unwrap();
        assert_eq!(s.step(Direction::Up), StepOutcome::Blocked);
    }
    #[test]
    fn walk_onto_goal_becomes_player_on_goal() {
        // @ .   → шаг вправо → поле: [Floor][PlayerOnGoal]
        let mut s = State::parse(include_str!("../tests/05a_walk_onto_goal.txt")).unwrap();
        assert_eq!(
            s.step(Direction::Right),
            StepOutcome::Moved { pushed: false }
        );
        let p = s.player();
        assert_eq!(p, (1, 2));
        assert_eq!(s.get(1, 2), Some(Tile::PlayerOnGoal));
        assert_eq!(s.get(1, 1), Some(Tile::Floor));
    }
    #[test]
    fn walk_off_goal_leaves_goal_behind() {
        // #####
        // #+  #
        // # $ #
        // #####
        let mut s = State::parse(include_str!("../tests/05b_walk_off_goal.txt")).unwrap();
        let p0 = s.player();
        assert_eq!(
            s.step(Direction::Right),
            StepOutcome::Moved { pushed: false }
        );
        assert_eq!(s.get(1, 2), Some(Tile::Player));
        assert_eq!(s.get(p0.0 as isize, p0.1 as isize), Some(Tile::Goal)); // ушёл с цели
    }

    #[test]
    fn push_box_onto_goal_becomes_box_on_goal() {
        // @$ .   → шаг вправо → [Floor][Player][BoxOnGoal]
        let mut s = State::parse(include_str!("../tests/06_push_onto_goal.txt")).unwrap();
        assert_eq!(
            s.step(Direction::Right),
            StepOutcome::Moved { pushed: true }
        );
        assert_eq!(s.get(2, 4), Some(Tile::BoxOnGoal));
    }

    #[test]
    fn push_box_off_goal_leaves_goal_under_player() {
        // @*     → шаг вправо → [Floor][PlayerOnGoal][Box]
        let mut s = State::parse(include_str!("../tests/07_push_off_goal.txt")).unwrap();
        assert_eq!(
            s.step(Direction::Right),
            StepOutcome::Moved { pushed: true }
        );
        // коробка ушла с цели на пол, а под игроком — цель
        let p = s.player();
        assert_eq!(s.get(p.0 as isize, p.1 as isize), Some(Tile::PlayerOnGoal));
    }

    #[test]
    fn undo_push_off_goal_restores_box_on_goal() {
        // @*  → шаг вправо (толчок) → undo → должно вернуться ровно @*
        let mut s = State::parse(include_str!("../tests/07_push_off_goal.txt")).unwrap();
        let before = s.clone();

        s.step(Direction::Right);
        s.undo_step(&HistoryStep {
            dir: Direction::Right,
            pushed: true,
        });

        assert_eq!(s, before);
    }
    #[test]
    fn undo_simple_move_restores_state() {
        let mut s = State::parse(include_str!("../tests/01.txt")).unwrap();
        let before = s.clone();

        s.step(Direction::Right);
        s.undo_step(&HistoryStep {
            dir: Direction::Right,
            pushed: false,
        });

        assert_eq!(s, before);
    }

    #[test]
    fn undo_push_from_goal_restores_box_on_goal() {
        // #####
        // #@* #
        // # $.#   ← вторая коробка и цель для валидности
        // #####
        // Игрок на Floor, коробка на Goal (*).
        let mut s = State::parse(include_str!("../tests/07b_push_from_goal.txt")).unwrap();
        let before = s.clone();

        s.step(Direction::Right); // pushed = true
        s.undo_step(&HistoryStep {
            dir: Direction::Right,
            pushed: true,
        });

        assert_eq!(s, before);
    }
    #[test]
    fn undo_push_from_goal_tp_goal_restores_player_on_goal() {
        let mut s = State::parse(include_str!("../tests/11_push_from_goal_to_goal.txt")).unwrap();
        let before = s.clone();
        s.step(Direction::Right); // pushed = true
        assert_eq!(s.get(1, 1), Some(Tile::Floor));
        assert_eq!(s.get(1, 2), Some(Tile::PlayerOnGoal));
        assert_eq!(s.get(1, 3), Some(Tile::BoxOnGoal));
        s.undo_step(&HistoryStep {
            dir: Direction::Right,
            pushed: true,
        });
        assert_eq!(s, before);
    }
    #[test]
    fn step_off_the_edge_is_blocked() {
        // Уровень без стены справа: игрок в правом столбце
        let mut s = State::parse(include_str!("../tests/08_edge.txt")).unwrap();
        assert_eq!(s.step(Direction::Right), StepOutcome::Blocked);
    }
    #[test]
    fn solved_when_all_boxes_on_goals() {
        let s = State::parse(include_str!("../tests/09_solved.txt")).unwrap();
        assert!(s.is_solved());
    }

    #[test]
    fn not_solved_with_box_on_floor() {
        let s = State::parse(include_str!("../tests/10_not_solved_and_last_push.txt")).unwrap();
        assert!(!s.is_solved());
    }

    #[test]
    fn solved_true_right_after_last_push() {
        let mut s = State::parse(include_str!("../tests/10_not_solved_and_last_push.txt")).unwrap();
        assert!(!s.is_solved());
        s.step(Direction::Right);
        assert!(s.is_solved());
    }

    #[test]
    fn parse_no_player() {
        let err = State::parse("#####\n# $.#\n#####").unwrap_err();
        assert!(matches!(err, StateError::NoPlayer));
        assert!(err.source().is_none());
    }

    #[test]
    fn parse_multiple_players() {
        let err = State::parse("#####\n#+$@#\n#####").unwrap_err();
        assert!(matches!(err, StateError::MultiplePlayers { count: 2 }));
        assert!(err.source().is_none());
    }

    #[test]
    fn parse_no_boxes() {
        let err = State::parse("#####\n# @.#\n#####").unwrap_err();
        assert!(matches!(err, StateError::NoBoxes));
        assert!(err.source().is_none());
    }

    #[test]
    fn parse_box_goal_mismatch() {
        let err = State::parse("#####\n#@$.#\n# . #\n#####").unwrap_err();
        assert!(matches!(
            err,
            StateError::BoxGoalMismatch { boxes: 1, goals: 2 }
        ));
        assert!(err.source().is_none());
    }

    #[test]
    fn parse_padding_spaces() {
        let s = State::parse("####\n#@$.\n#####").unwrap();
        assert_eq!(s.width(), 5);
    }

    #[test]
    fn parse_invalid_char() {
        let err = State::parse("#####\n#@X.#\n#####").unwrap_err();
        assert!(matches!(
            err,
            StateError::Tile {
                error: TileError::InvalidChar('X'),
                row: 1,
                col: 2,
            }
        ));
        // source() → Some(&TileError)
        let src = err.source().expect("Tile должен иметь source");
        assert!(src.downcast_ref::<TileError>().is_some());
    }
    #[test]
    fn boxes_off_goal_counts_boxes_not_on_goal() {
        // @$ .  → одна коробка на полу, одна цель
        let s = State::parse("######\n#@$ .#\n######").unwrap();
        assert_eq!(s.boxes_off_goal, 1);
        assert!(!s.is_solved());
    }

    #[test]
    fn boxes_off_goal_zero_when_all_boxes_on_goals() {
        // @$#   → коробка уже на цели (*)
        let s = State::parse("#####\n#@* #\n#  * #\n#####").unwrap();
        assert_eq!(s.boxes_off_goal, 0);
        assert!(s.is_solved());
    }

    #[test]
    fn boxes_off_goal_updates_on_push_to_goal() {
        let mut s = State::parse("######\n#@$. #\n######").unwrap();
        s.step(Direction::Right); // коробка на цель
        assert_eq!(s.boxes_off_goal, 0);
        assert!(s.is_solved());
    }

    #[test]
    fn boxes_off_goal_updates_on_undo() {
        let mut s = State::parse("######\n#@$ .#\n######").unwrap();
        s.step(Direction::Right);
        s.undo_step(&HistoryStep {
            dir: Direction::Right,
            pushed: true,
        });
        assert_eq!(s.boxes_off_goal, 1);
        assert!(!s.is_solved());
    }

    // --- boxes_on_goal / overwrite_from ---

    #[test]
    fn boxes_on_goal_matches_total_when_solved() {
        let s = State::parse(include_str!("../tests/09_solved.txt")).unwrap();
        assert_eq!(s.boxes_total(), 1);
        assert_eq!(s.boxes_on_goal(), s.boxes_total());
    }

    #[test]
    fn boxes_on_goal_is_zero_when_none_on_goal() {
        let s = State::parse(include_str!("../tests/10_not_solved_and_last_push.txt")).unwrap();
        assert_eq!(s.boxes_total(), 1);
        assert_eq!(s.boxes_on_goal(), 0);
    }

    #[test]
    fn overwrite_from_between_levels_copies_all_fields() {
        // оба 7×5 → overwrite_from допустим; число коробок разное (1 vs 2),
        // поэтому тест ловит забытое копирование boxes_total (п.2).
        let mut a = State::parse(include_str!("../tests/06_push_onto_goal.txt")).unwrap();
        let b = State::parse(include_str!("../tests/11_push_from_goal_to_goal.txt")).unwrap();
        assert_eq!(a.width(), b.width());
        assert_eq!(a.height(), b.height());
        assert_ne!(a.boxes_total(), b.boxes_total());

        a.overwrite_from(&b);
        assert_eq!(a, b);
        assert_eq!(a.boxes_total(), 2);
    }
}
