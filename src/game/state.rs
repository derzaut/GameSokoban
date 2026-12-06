#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TileError {
    InvalidChar(char),
}

impl std::fmt::Display for TileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TileError::InvalidChar(c) => write!(f, "неизвестный символ '{c:?}'", c = c),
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
    MultiplePlayers { count: usize },
    NoBoxes,
    BoxGoalMismatch { boxes: usize, goals: usize },
    SizeMismatch { initial_width: usize, current_width: usize },
    InvalidChar { row: usize, col: usize, ch: char },
}

impl std::fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErrorKind::NoPlayer => write!(f, "нет игрока (@ или +)"),
            ErrorKind::MultiplePlayers { count } => write!(f, "игроков {count}, нужен один"),
            ErrorKind::NoBoxes => write!(f, "нет коробок"),
            ErrorKind::BoxGoalMismatch { boxes, goals } =>
                write!(f, "коробок {boxes}, целей {goals} — не совпадает"),
            ErrorKind::SizeMismatch { initial_width, current_width } =>
                write!(f, "ширина {current_width}, должна быть {initial_width}"),
            ErrorKind::InvalidChar { row, col, ch } =>
                write!(f, "символ {ch:?} в строке {row}, колонке {col}"),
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

#[derive(Clone)]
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
            if r == 0 { initial_width = line.len(); }
            else if line.len() != initial_width {
                return Err(ErrorKind::SizeMismatch { initial_width, current_width: line.len() });
            }
            let mut row = Vec::new();
            for (c, ch) in line.chars().enumerate() {
                let tile = Tile::from_char(ch).map_err(|_| ErrorKind::InvalidChar { row: r, col: c, ch })?;
                if ch=='$' || ch=='*' {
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
        }else if box_count != goal_count {
            return Err(ErrorKind::BoxGoalMismatch { boxes: box_count, goals: goal_count });
        }
        let player = match player {
            None => return Err(ErrorKind::NoPlayer),
            Some(p) if player_count > 1 => {
                return Err(ErrorKind::MultiplePlayers { count: player_count })
            }
            Some(p) => p,
        };
        Ok(State { grid, player })
    }

    // Безопасное обращение по координатам: за границей поля — None.
    // Это как раз Option в действии: выход за край = нет клетки.
    pub(crate) fn get(&self, r: isize, c: isize) -> Option<Tile> {
        self.grid.get(r as usize)?.get(c as usize).copied()
    }

    fn set(&mut self, r: usize, c: usize, t: Tile) {
        self.grid[r][c] = t;
    }

    // Один шаг. Возвращает StepOutcome, который говорит о результате.
    // Сердце игры: если впереди коробка — смотрим клетку ЗА ней.
    pub fn step(&mut self, d: Direction) -> StepOutcome {
        let (dr, dc) = d.delta();
        let (pr, pc) = (self.player.0 as isize, self.player.1 as isize);
        let (tr, tc) = (pr + dr, pc + dc);

        let target = match self.get(tr, tc) {
            Some(t) => t,
            None => return StepOutcome::Blocked,          // край поля
        };

        let leave_here = if self.get(pr, pc) == Some(Tile::PlayerOnGoal) {
            Tile::Goal
        } else {
            Tile::Floor
        };

        match target {
            Tile::Wall => StepOutcome::Blocked,           // ← было false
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
                        StepOutcome::Moved { pushed: true }    // ← было true
                    }
                    _ => StepOutcome::Blocked,                 // за коробкой стена/коробка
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
                StepOutcome::Moved { pushed: false }           // ← было true
            }
        }
    }

    // Отмена хода. Принимает последний ход и флаг, была ли толкнута коробка.
    pub fn undo_step(&mut self, d: Direction, pushed: bool) {
        let (dr, dc) = d.delta();
        let (pr, pc) = (self.player.0 as isize, self.player.1 as isize);
        let (tr, tc) = (pr - dr, pc - dc);
        let target = self.get(tr, tc);
        match target {
            Some(Tile::Floor) => {
                self.set(tr as usize, tc as usize, Tile::Player);
            }
            Some(Tile::Goal) => {
                self.set(tr as usize, tc as usize, Tile::PlayerOnGoal);
            }
            _ => (),
        }
        let player = self.get(pr, pc);
        match player {
            Some(Tile::PlayerOnGoal) => {
                if pushed {
                    self.set(pr as usize, pc as usize, Tile::BoxOnGoal)
                }else{
                    self.set(pr as usize, pc as usize, Tile::Goal)
                }
            }
            Some(Tile::Player) => {
                if pushed {
                    self.set(pr as usize, pc as usize, Tile::Box)
                }else{
                    self.set(pr as usize, pc as usize, Tile::Floor)
                }
            }
            _ => (),
        }
        if pushed {
            let (br, bc) = (pr + dr, pc + dc);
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
        self.player = (tr as usize, tc as usize);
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

//#[test]
//fn walk_into_floor_moves_without_push() {
//    let mut s = /* State с игроком и свободной клеткой впереди */;
//    assert_eq!(s.step(Direction::Right), StepOutcome::Moved { pushed: false });
//}
//
//#[test]
//fn push_box_into_floor() {
//    let mut s = /* ... */;
//    assert_eq!(s.step(Direction::Right), StepOutcome::Moved { pushed: true });
//    // и коробка реально сдвинулась:
//    // assert_eq!(s.get(...), Some(Tile::Box));
//}
//
//#[test]
//fn push_box_into_wall_is_blocked() {
//    let mut s = /* ... */;
//    assert_eq!(s.step(Direction::Right), StepOutcome::Blocked);
//}
//
//#[test]
//fn walk_into_wall_is_blocked() {
//    let mut s = /* ... */;
//    assert_eq!(s.step(Direction::Up), StepOutcome::Blocked);
//}
