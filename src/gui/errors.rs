use ggez::GameError;
use sokoban::game::loads::LoadError;

#[derive(Debug)]
pub enum GuiError {
    Io(std::io::Error),
    Load(LoadError),
    Game(GameError),
}

impl std::fmt::Display for GuiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GuiError::Io(e) => write!(f, "ошибка ввода-вывода: {e}"),
            GuiError::Load(e) => write!(f, "{e}"),
            GuiError::Game(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for GuiError {}

// Конверсии — каждый источник ошибок «заворачивается» в свой вариант
impl From<std::io::Error> for GuiError {
    fn from(e: std::io::Error) -> Self {
        GuiError::Io(e)
    }
}

impl From<LoadError> for GuiError {
    fn from(e: LoadError) -> Self {
        GuiError::Load(e)
    }
}

impl From<GameError> for GuiError {
    fn from(e: GameError) -> Self {
        GuiError::Game(e)
    }
}
