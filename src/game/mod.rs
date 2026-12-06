pub mod level;
pub mod state;
use crate::game::state::{Direction, State, StepOutcome};

pub struct GameSokoban {
    state: State,
    initial: State,          // или сохранённый текст уровня — для рестарта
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

    pub fn step(&mut self, direction: Direction) -> StepOutcome {
        let outcome = self.state.step(direction);
        if let StepOutcome::Moved { pushed } = outcome {
            self.history.push((direction, pushed));
        }
        outcome
    }

    pub fn moves(&self) -> usize {
        self.history.len()
    }

    pub fn undo(&mut self)-> bool {
        if self.history.is_empty() {
            false
        }else{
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