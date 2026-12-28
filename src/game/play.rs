// src/game/play.rs
use crate::game::state::{Direction, State, StepOutcome, HistoryStep};

/// Толчок ящика игроком.
/// `from` — где была коробка (в эту клетку встал игрок),
/// `to` — куда встала коробка.
/// При отмене — обратное перемещение: from/to меняются местами.
/// `onto_goal`/`left_goal` — факты о переходе, одинаковые для хода и отмены.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Push {
    pub from: (usize, usize),
    pub to: (usize, usize),
    pub onto_goal: bool,
    pub left_goal: bool,
}

/// Запись о последнем ходе.
/// `push` — если был толчок, то информация о нём.
/// `dir` — направление хода, при отмене это направление отменяемого хода.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveRecord {
    pub dir: Direction,
    pub push: Option<Push>,
}

fn shift(pos: (usize, usize), d: Direction) -> Option<(usize, usize)> {
    let (dr, dc) = d.delta();
    Some((pos.0.checked_add_signed(dr)?, pos.1.checked_add_signed(dc)?))
}

/// Игра Сокобан.
pub struct GameSokoban {
    state: State,
    initial: State, // начальное состояние для reset()
    history: Vec<HistoryStep>,
    pushes: usize,
    last: Option<MoveRecord>,
    facing: Direction,
}

impl GameSokoban {
    pub fn new(initial: State) -> Self {
        Self {
            state: initial.clone(), // создание клона для игры
            initial,                // сохранение начального состояния для reset()
            history: Vec::new(),
            pushes: 0,
            last: None,
            facing: Direction::Up,
        }
    }

    pub fn step(&mut self, direction: Direction) -> StepOutcome {
        self.facing = direction;
        if self.is_solved() {
            self.last = None;
            return StepOutcome::Blocked;
        }

        let outcome = self.state.step(direction);

        match outcome {
            StepOutcome::Blocked => self.last = None,
            StepOutcome::Moved { pushed } => {
                self.history.push(HistoryStep {
                    dir: direction,
                    pushed,
                });
                if pushed {
                    self.pushes += 1;
                }

                let from = self.state.player();
                let push = if pushed {
                    shift(from, direction).map(|to| Push {
                        from,
                        to,
                        onto_goal: self.state.is_goal(to.0, to.1),
                        left_goal: self.state.is_goal(from.0, from.1),
                    })
                } else {
                    None
                };
                debug_assert_eq!(pushed, push.is_some());
                self.last = Some(MoveRecord {
                    dir: direction,
                    push,
                });
            }
        }
        outcome
    }

    pub fn can_undo(&self) -> bool {
        !self.history.is_empty() && !self.is_solved()
    }

    pub fn undo(&mut self) -> bool {
        if self.is_solved() {
            self.last = None;
            return false;
        }
        let Some(history_step) = self.history.pop() else {
            self.last = None;
            return false;
        };
        let (direction, pushed) = (history_step.dir, history_step.pushed);
        self.facing = direction.opposite();
        let before = self.state.player();
        self.state.undo_step(&history_step);
        if pushed {
            self.pushes -= 1;
        }

        let push = if pushed {
            shift(before, direction).map(|from| Push {
                from,
                to: before,
                onto_goal: self.state.is_goal(before.0, before.1),
                left_goal: self.state.is_goal(from.0, from.1),
            })
        } else {
            None
        };
        debug_assert_eq!(pushed, push.is_some());
        self.last = Some(MoveRecord {
            dir: direction,
            push,
        });
        true
    }

    pub fn reset(&mut self) {
        self.state.overwrite_from(&self.initial); // перезапись состояния до начального без аллокации
        self.history.clear();
        self.pushes = 0;
        self.last = None;
        self.facing = Direction::Up;
    }

    pub fn is_solved(&self) -> bool {
        self.state.is_solved()
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn moves(&self) -> usize {
        self.history.len()
    }

    pub fn pushes(&self) -> usize {
        self.pushes
    }

    pub fn last_move(&self) -> Option<MoveRecord> {
        self.last
    }

    pub fn facing(&self) -> Direction {
        self.facing
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> State {
        State::parse("######\n#@$ .#\n######").unwrap()
    }

    #[test]
    fn moves_counts_only_successful_moves() {
        let mut g = GameSokoban::new(state());
        g.step(Direction::Up); // Blocked (стена)
        assert_eq!(g.moves(), 0);
        g.step(Direction::Right); // Moved
        assert_eq!(g.moves(), 1);
    }

    #[test]
    fn undo_restores_state_and_decrements_moves() {
        let mut g = GameSokoban::new(state());
        let p0 = g.state().player();
        g.step(Direction::Right);
        assert!(g.undo());
        assert_eq!(g.state().player(), p0);
        assert_eq!(g.moves(), 0);
    }

    #[test]
    fn undo_on_empty_history_returns_false() {
        let mut g = GameSokoban::new(state());
        assert!(!g.undo());
    }

    #[test]
    fn reset_returns_to_initial() {
        let mut g = GameSokoban::new(state());
        let s = g.state().clone();
        g.step(Direction::Right);
        g.reset();
        assert_eq!(g.state(), &s);
        assert_eq!(g.moves(), 0);
    }

    // --- после победы ---
    #[test]
    fn step_after_solve_is_blocked() {
        // Уровень, который решается одним толчком: @$ . → шаг вправо → победа
        let mut g =
            GameSokoban::new(State::parse("######\n#    #\n#@$. #\n#    #\n######").unwrap());
        assert!(!g.is_solved());

        // толкаем коробку на цель — уровень решён
        assert_eq!(
            g.step(Direction::Right),
            StepOutcome::Moved { pushed: true }
        );
        assert!(g.is_solved());

        let moves_before = g.moves();
        let pushes_before = g.pushes();
        let state_before: Vec<_> = g.state().tiles().collect();
        let player_before = g.state().player();

        // любой шаг после победы — Blocked, счётчики и поле не меняются
        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            assert_eq!(g.step(dir), StepOutcome::Blocked);
        }

        assert_eq!(g.moves(), moves_before);
        assert_eq!(g.pushes(), pushes_before);
        assert_eq!(g.state().player(), player_before);
        assert_eq!(g.state().tiles().collect::<Vec<_>>(), state_before);
    }

    #[test]
    fn undo_after_solve_returns_false() {
        let mut g = GameSokoban::new(State::parse("######\n#@$. #\n######").unwrap());
        g.step(Direction::Right);
        assert!(g.is_solved());

        let moves_before = g.moves();
        let pushes_before = g.pushes();
        let state_before: Vec<_> = g.state().tiles().collect();
        let player_before = g.state().player();

        // undo после победы запрещён: ни счётчики, ни поле не меняются
        assert!(!g.undo());
        assert_eq!(g.moves(), moves_before);
        assert_eq!(g.pushes(), pushes_before);
        assert_eq!(g.state().player(), player_before);
        assert_eq!(g.state().tiles().collect::<Vec<_>>(), state_before);
        assert!(g.is_solved());
    }

    #[test]
    fn reset_after_solve_starts_new_round() {
        let mut g = GameSokoban::new(State::parse("######\n#@$. #\n######").unwrap());
        let p0 = g.state().player();
        g.step(Direction::Right);
        assert!(g.is_solved());
        assert_eq!(g.moves(), 1);
        assert_eq!(g.pushes(), 1);

        g.reset();

        // поле вернулось к начальному, счётчики обнулились, победа снята
        assert_eq!(g.state().player(), p0);
        assert_eq!(g.moves(), 0);
        assert_eq!(g.pushes(), 0);
        assert!(!g.is_solved());

        // и уровень снова решается
        assert_eq!(
            g.step(Direction::Right),
            StepOutcome::Moved { pushed: true }
        );
        assert!(g.is_solved());
    }

    // --- счётчики ---

    #[test]
    fn pushes_counts_only_pushes() {
        let mut g = GameSokoban::new(State::parse("######\n#@ $.#\n#####").unwrap());
        assert_eq!(
            g.step(Direction::Right),
            StepOutcome::Moved { pushed: false }
        );
        assert_eq!(g.moves(), 1);
        assert_eq!(g.pushes(), 0);
        assert_eq!(
            g.step(Direction::Right),
            StepOutcome::Moved { pushed: true }
        );
        assert_eq!(g.moves(), 2);
        assert_eq!(g.pushes(), 1);
    }

    #[test]
    fn undo_decrements_moves_and_restores_pushes() {
        let mut g = GameSokoban::new(State::parse("#####\n#@$.#\n#####").unwrap());
        g.step(Direction::Right); // pushed = true, moves = 1, pushes = 1
        assert_eq!((g.moves(), g.pushes()), (1, 1));
        // undo после победы запрещён — проверим на уровне, где победы нет
        let mut g2 = GameSokoban::new(State::parse("######\n#@$ .#\n######").unwrap());
        g2.step(Direction::Right); // pushed = true, но не победа (цель не под коробкой? — см. ниже)
        assert!(g2.undo());
        assert_eq!((g2.moves(), g2.pushes()), (0, 0));
    }

    // --- несколько ходов и undo ---

    #[test]
    fn undo_multiple_moves_in_reverse_order() {
        // ######
        // #@$..#
        // # $  #
        // ######
        let mut g =
            GameSokoban::new(State::parse("######\n#@$..#\n# $  #\n#    #\n######").unwrap());
        let p0 = g.state().player();
        let s0: Vec<_> = g.state().tiles().collect();

        // несколько обычных ходов вниз-вправо
        g.step(Direction::Down);
        g.step(Direction::Right);
        assert_eq!(g.moves(), 2);

        assert!(g.undo());
        assert!(g.undo());
        assert_eq!(g.state().player(), p0);
        assert_eq!(g.state().tiles().collect::<Vec<_>>(), s0);
        assert_eq!(g.moves(), 0);
        assert!(!g.undo()); // история пуста
    }
    // --- last_move / Push: флаги перехода ---
    #[test]
    fn move_without_push_sets_last_move_with_dir_only() {
        let mut g = GameSokoban::new(State::parse(include_str!("../tests/01.txt")).unwrap());
        g.step(Direction::Right);
        let m = g
            .last_move()
            .expect("last_move должен быть Some после успешного хода");
        assert_eq!(m.dir, Direction::Right);
        assert!(m.push.is_none());
    }

    #[test]
    fn push_onto_floor_flags() {
        let mut g = GameSokoban::new(State::parse(include_str!("../tests/02.txt")).unwrap());
        g.step(Direction::Right);
        let p = g.last_move().unwrap().push.expect("должен быть push");
        assert!(!p.onto_goal);
        assert!(!p.left_goal);
    }

    #[test]
    fn push_onto_goal_sets_onto_goal_flag_and_from_is_player() {
        let mut g =
            GameSokoban::new(State::parse(include_str!("../tests/06_push_onto_goal.txt")).unwrap());
        g.step(Direction::Right);
        let p = g.last_move().unwrap().push.expect("должен быть push");
        assert!(p.onto_goal);
        assert!(!p.left_goal);
        assert_eq!(p.from, g.state().player());
    }

    #[test]
    fn push_off_goal_sets_left_goal_flag() {
        let mut g =
            GameSokoban::new(State::parse(include_str!("../tests/07_push_off_goal.txt")).unwrap());
        g.step(Direction::Right);
        let p = g.last_move().unwrap().push.expect("должен быть push");
        assert!(!p.onto_goal);
        assert!(p.left_goal);
    }

    #[test]
    fn push_from_goal_to_goal_sets_both_flags_and_keeps_boxes_off_goal() {
        let mut g = GameSokoban::new(
            State::parse(include_str!("../tests/11_push_from_goal_to_goal.txt")).unwrap(),
        );
        let before = g.state().boxes_off_goal();
        g.step(Direction::Right);
        let p = g.last_move().unwrap().push.expect("должен быть push");
        assert!(p.onto_goal);
        assert!(p.left_goal);
        assert_eq!(g.state().boxes_off_goal(), before);
    }

    #[test]
    fn undo_of_push_sets_inverse_flags_and_to_is_player_plus_delta() {
        // Две коробки, две цели. Толчок вправо ставит первую коробку на цель (onto_goal=true),
        // но вторая остаётся на полу → is_solved() == false, undo разрешён.
        //   ########
        //   #@$.  ##
        //   # $ .  #
        //   ########
        let mut g =
            GameSokoban::new(State::parse("########\n#@$.  ##\n# $ .  #\n########").unwrap());

        g.step(Direction::Right);
        assert!(!g.is_solved(), "после толчка уровень не должен быть решён");
        assert!(g.can_undo());

        assert!(g.undo());
        let p = g
            .last_move()
            .unwrap()
            .push
            .expect("после undo толчка push должен быть");
        // шаг был onto_goal=true/left_goal=false → undo даёт инверсию
        assert!(!p.onto_goal);
        assert!(p.left_goal);

        // push.to == player_after_undo + delta(исходного направления)
        let (pr, pc) = g.state().player();
        let (dr, dc) = Direction::Right.delta();
        let expected = ((pr as isize + dr) as usize, (pc as isize + dc) as usize);
        assert_eq!(p.to, expected);
    }

    // --- blocked / reset / failed undo ---

    #[test]
    fn blocked_move_clears_last_move() {
        let mut g = GameSokoban::new(State::parse(include_str!("../tests/03.txt")).unwrap());
        g.step(Direction::Right); // блокировано стеной
        assert!(g.last_move().is_none());
    }

    #[test]
    fn reset_clears_last_move_and_facing() {
        let mut g = GameSokoban::new(State::parse(include_str!("../tests/01.txt")).unwrap());
        g.step(Direction::Right);
        g.step(Direction::Down);
        assert!(g.last_move().is_some());
        g.reset();
        assert!(g.last_move().is_none());
        assert_eq!(g.facing(), Direction::Up);
    }

    #[test]
    fn failed_undo_keeps_last_move_none_and_facing_unchanged() {
        let mut g = GameSokoban::new(State::parse(include_str!("../tests/01.txt")).unwrap());
        let f0 = g.facing();
        assert!(!g.undo());
        assert!(g.last_move().is_none());
        assert_eq!(g.facing(), f0);
    }

    #[test]
    fn facing_after_blocked_and_failed_undo_is_direction_of_blocked_attempt() {
        // репро из п.1: #@$ .#
        let mut g = GameSokoban::new(State::parse("######\n#@$ .#\n######").unwrap());
        g.step(Direction::Left); // блокировано: слева стена
        assert!(g.last_move().is_none());
        assert!(!g.undo()); // история пуста — facing не должен сбрасываться
        assert_eq!(g.facing(), Direction::Left);
    }

    #[test]
    fn undo_after_blocked_uses_undone_direction_not_current_facing() {
        let mut g = GameSokoban::new(State::parse("######\n#@$ .#\n######").unwrap());
        g.step(Direction::Right); // толчок, facing = Right
        g.step(Direction::Up); // стена, facing = Up
        assert_eq!(g.facing(), Direction::Up);
        assert!(g.undo()); // отменяем Right → игрок идёт влево
        assert_eq!(g.facing(), Direction::Left);
        assert_eq!(g.last_move().unwrap().dir, Direction::Right); // dir — отменяемого хода
    }

    // --- can_undo ---

    #[test]
    fn can_undo_before_after_move_and_after_solve() {
        // до хода: false
        let mut g = GameSokoban::new(State::parse(include_str!("../tests/01.txt")).unwrap());
        assert!(!g.can_undo());

        // после не решающего хода: true
        g.step(Direction::Right);
        assert!(g.can_undo());
        assert!(!g.is_solved());

        // после победы: false
        let mut g2 =
            GameSokoban::new(State::parse(include_str!("../tests/06_push_onto_goal.txt")).unwrap());
        g2.step(Direction::Right);
        assert!(g2.is_solved());
        assert!(!g2.can_undo());
    }
}
