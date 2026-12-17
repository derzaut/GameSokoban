use crate::game::state::{Direction, State, StepOutcome};

pub struct GameSokoban {
    state: State,
    initial: State, // начальное состояние для reset()
    history: Vec<(Direction, bool)>,
    pushes: usize,
}

impl GameSokoban {
    pub fn new(initial: State) -> Self {
        Self {
            state: initial.clone(), // создание клона для игры
            initial,                // сохранение начального состояния для reset()
            history: Vec::new(),
            pushes: 0,
        }
    }

    pub fn step(&mut self, direction: Direction) -> StepOutcome {
        if self.is_solved() {
            return StepOutcome::Blocked;
        }
        let outcome = self.state.step(direction);
        if let StepOutcome::Moved { pushed } = outcome {
            self.history.push((direction, pushed));
            if pushed {
                self.pushes += 1;
            }
        }
        outcome
    }

    pub fn moves(&self) -> usize {
        self.history.len()
    }

    pub fn pushes(&self) -> usize {
        debug_assert_eq!(
            self.pushes,
            self.history.iter().filter(|(_, p)| *p).count(),
            "число толчков не совпадает с историей",
        );
        self.pushes
    }

    pub fn undo(&mut self) -> bool {
        if self.is_solved() {
            return false;
        }
        let Some((direction, pushed)) = self.history.pop() else {
            return false;
        };
        self.state.undo_step(direction, pushed);
        if pushed {
            self.pushes -= 1;
        }
        true
    }

    pub fn reset(&mut self) {
        self.state.overwrite_from(&self.initial); // перезапись состояния до начального без аллокации
        self.history.clear();
        self.pushes = 0;
    }

    pub fn is_solved(&self) -> bool {
        self.state.is_solved()
    }

    pub fn state(&self) -> &State {
        &self.state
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
        let p0 = g.state().player();
        g.step(Direction::Right);
        g.reset();
        assert_eq!(g.state().player(), p0);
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
}
