pub mod level;
pub mod state;
use crate::game::state::{Direction, State, StepOutcome};

pub struct GameSokoban {
    state: State,
    initial: State, // начальное состояние для reset()
    history: Vec<(Direction, bool)>,
}

impl GameSokoban {
    pub fn new(initial: State) -> Self {
        Self {
            state: initial.clone(),
            initial,
            history: Vec::new(),
        }
    }

    pub fn step(&mut self, direction: Direction) -> bool {
        if self.is_solved() {
            return false;
        }
        let outcome = self.state.step(direction);
        if let StepOutcome::Moved { pushed } = outcome {
            self.history.push((direction, pushed));
            return true;
        }
        false
    }

    pub fn moves(&self) -> usize {
        self.history.len()
    }

    pub fn pushes(&self) -> usize {
        self.history.iter().filter(|(_, pushed)| *pushed).count()
    }

    pub fn undo(&mut self) -> bool {
        if self.history.is_empty() || self.is_solved() {
            false
        } else {
            let (direction, pushed) = self.history.pop().expect("history is not empty");
            self.state.undo_step(direction, pushed);
            true
        }
    }

    pub fn reset(&mut self) {
        self.state = self.initial.clone();
        self.history.clear();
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
}
