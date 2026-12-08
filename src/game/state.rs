#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TileError {
    InvalidChar(char),
}

impl std::fmt::Display for TileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TileError::InvalidChar(c) => write!(f, "неизвестный символ '{c:?}'"),
        }
    }
}

impl std::error::Error for TileError {}
// Типы клеток поля. Это enum — аналог union'а вариантов,
// и вся игровая логика будет построена на match по ним.
#[derive(Clone, Copy, PartialEq, Debug)]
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
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn delta(self) -> (isize, isize) {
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
}

#[derive(Debug)]
pub enum ErrorKind {
    NoPlayer,
    MultiplePlayers {
        count: usize,
    },
    NoBoxes,
    BoxGoalMismatch {
        boxes: usize,
        goals: usize,
    },
    SizeMismatch {
        initial_width: usize,
        current_width: usize,
    },
    InvalidChar {
        row: usize,
        col: usize,
        ch: char,
    },
}

impl std::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorKind::NoPlayer => write!(f, "нет игрока (@ или +)"),
            ErrorKind::MultiplePlayers { count } => write!(f, "игроков {count}, нужен один"),
            ErrorKind::NoBoxes => write!(f, "нет коробок"),
            ErrorKind::BoxGoalMismatch { boxes, goals } => {
                write!(f, "коробок {boxes}, целей {goals} — не совпадает")
            }
            ErrorKind::SizeMismatch {
                initial_width,
                current_width,
            } => write!(f, "ширина {current_width}, должна быть {initial_width}"),
            ErrorKind::InvalidChar { row, col, ch } => {
                write!(f, "символ {ch:?} в строке {row}, колонке {col}")
            }
        }
    }
}

impl std::error::Error for ErrorKind {}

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

#[derive(Debug, Clone)]
pub struct State {
    grid: Vec<Vec<Tile>>,
    player: (usize, usize),
}

impl State {
    pub(crate) fn parse(text: &str) -> Result<State, ErrorKind> {
        let mut grid = Vec::new();
        let mut player: Option<(usize, usize)> = None;
        let mut initial_width = 0;
        let mut player_count = 0;
        let mut box_count = 0;
        let mut goal_count = 0;
        for (r, line) in text.lines().enumerate() {
            if r == 0 {
                initial_width = line.chars().count();
            } else if line.chars().count() != initial_width {
                return Err(ErrorKind::SizeMismatch {
                    initial_width,
                    current_width: line.len(),
                });
            }
            let mut row = Vec::new();
            for (c, ch) in line.chars().enumerate() {
                let tile = Tile::from_char(ch).map_err(|_| ErrorKind::InvalidChar {
                    row: r,
                    col: c,
                    ch,
                })?;
                if ch == '$' || ch == '*' {
                    box_count += 1;
                }
                if ch == '@' || ch == '+' {
                    player = Some((r, c));
                    player_count += 1;
                }
                if ch == '.' || ch == '*' || ch == '+' {
                    goal_count += 1;
                }
                row.push(tile);
            }
            grid.push(row);
        }
        if box_count == 0 {
            return Err(ErrorKind::NoBoxes);
        } else if box_count != goal_count {
            return Err(ErrorKind::BoxGoalMismatch {
                boxes: box_count,
                goals: goal_count,
            });
        }
        let player = match player {
            None => return Err(ErrorKind::NoPlayer),
            Some(_) if player_count > 1 => {
                return Err(ErrorKind::MultiplePlayers {
                    count: player_count,
                });
            }
            Some(p) => p,
        };
        Ok(State { grid, player })
    }

    // Безопасное обращение по координатам: за границей поля — None.
    // Это как раз Option в действии: выход за край = нет клетки.
    fn get(&self, r: isize, c: isize) -> Option<Tile> {
        self.grid.get(r as usize)?.get(c as usize).copied()
    }

    fn set(&mut self, r: usize, c: usize, t: Tile) {
        self.grid[r][c] = t;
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
            _ => {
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
        }
    }

    // Отмена хода. Принимает последний ход и флаг, была ли толкнута коробка.
    pub(crate) fn undo_step(&mut self, d: Direction, pushed: bool) {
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
            _ => (),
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
            _ => (),
        }
        if pushed {
            let (br, bc) = (tr + dr, tc + dc);
            let box_tile = self.get(br, bc);
            match box_tile {
                Some(Tile::Box) => {
                    self.set(br as usize, bc as usize, Tile::Floor);
                }
                Some(Tile::BoxOnGoal) => {
                    self.set(br as usize, bc as usize, Tile::Goal);
                }
                _ => (),
            }
        }
        self.player = (pr as usize, pc as usize);
    }

    // Победа: не осталось ни одной коробки мимо цели.
    pub fn is_solved(&self) -> bool {
        !self.tiles().any(|t| t == Tile::Box)
    }

    // Получение всех клеток поля.
    pub fn tiles(&self) -> impl Iterator<Item = Tile> + '_ {
        self.grid.iter().flatten().copied()
    }

    /// Ширина/высота — часто нужны рендеру для отступов/центрирования.
    pub fn width(&self) -> usize {
        self.grid.first().map_or(0, |r| r.len())
    }
    pub fn height(&self) -> usize {
        self.grid.len()
    }

    /// Позиция игрока — если рендер захочет подсветить.
    pub fn player(&self) -> (usize, usize) {
        self.player
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
        let before: Vec<_> = s.tiles().collect();
        let p_before = s.player();

        s.step(Direction::Right);
        s.undo_step(Direction::Right, true);

        assert_eq!(s.player(), p_before);
        assert_eq!(s.tiles().collect::<Vec<_>>(), before);
    }
    #[test]
    fn undo_simple_move_restores_state() {
        let mut s = State::parse(include_str!("../tests/01.txt")).unwrap();
        let before: Vec<_> = s.tiles().collect();
        let p_before = s.player();

        s.step(Direction::Right);
        s.undo_step(Direction::Right, false);

        assert_eq!(s.player(), p_before);
        assert_eq!(s.tiles().collect::<Vec<_>>(), before);
    }

    #[test]
    fn undo_push_from_goal_restores_box_on_goal() {
        // #####
        // #@* #
        // # $.#   ← вторая коробка и цель для валидности
        // #####
        // Игрок на Floor, коробка на Goal (*).
        let mut s = State::parse(include_str!("../tests/07b_push_from_goal.txt")).unwrap();
        let before: Vec<_> = s.tiles().collect();
        let p_before = s.player();

        s.step(Direction::Right); // pushed = true
        s.undo_step(Direction::Right, true);

        assert_eq!(s.player(), p_before);
        assert_eq!(s.tiles().collect::<Vec<_>>(), before);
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
        assert!(matches!(err, ErrorKind::NoPlayer));
    }

    #[test]
    fn parse_multiple_players() {
        let err = State::parse("#####\n#+$@#\n#####").unwrap_err();
        assert!(matches!(err, ErrorKind::MultiplePlayers { count: 2 }));
    }

    #[test]
    fn parse_no_boxes() {
        let err = State::parse("#####\n# @.#\n#####").unwrap_err();
        assert!(matches!(err, ErrorKind::NoBoxes));
    }

    #[test]
    fn parse_box_goal_mismatch() {
        let err = State::parse("#####\n#@$.#\n# . #\n#####").unwrap_err();
        assert!(matches!(
            err,
            ErrorKind::BoxGoalMismatch { boxes: 1, goals: 2 }
        ));
    }

    #[test]
    fn parse_size_mismatch() {
        let err = State::parse("####\n#@$.\n#####").unwrap_err();
        assert!(matches!(err, ErrorKind::SizeMismatch { .. }));
    }

    #[test]
    fn parse_invalid_char() {
        let err = State::parse("#####\n#@X.#\n#####").unwrap_err();
        assert!(matches!(
            err,
            ErrorKind::InvalidChar {
                row: 1,
                col: 2,
                ch: 'X',
            }
        ));
    }
}
