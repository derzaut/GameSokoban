// src/console/mod.rs
pub mod render;
use crate::console::render::{RenderParams, render};
use sokoban::game::{
    GameSokoban,
    loads::{LoadError, load_levels},
    state::{Direction, State, StepOutcome},
};
use std::io::{self, Write};

#[derive(Debug)]
pub enum ConsoleError {
    Io(std::io::Error),
    Load(LoadError),
}

impl std::fmt::Display for ConsoleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConsoleError::Io(e) => write!(f, "ошибка ввода-вывода: {e}"),
            ConsoleError::Load(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for ConsoleError {}

// Конверсии — каждый источник ошибок «заворачивается» в свой вариант
impl From<std::io::Error> for ConsoleError {
    fn from(e: std::io::Error) -> Self {
        ConsoleError::Io(e)
    }
}

impl From<LoadError> for ConsoleError {
    fn from(e: LoadError) -> Self {
        ConsoleError::Load(e)
    }
}

fn read_command() -> Option<String> {
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line),
    }
}

pub fn check_levels_file(path: &str) -> Result<(), String> {
    match sokoban::game::loads::check_levels_file(path) {
        Ok(report) if report.is_ok() => {
            println!(
                "{path}: OK, уровней — {} ({})",
                report.level_count.unwrap_or(0),
                report.title.as_deref().unwrap_or("без названия"),
            );
            Ok(())
        }
        Ok(report) => {
            eprintln!("{path}: найдено ошибок — {}", report.errors.len());
            for e in &report.errors {
                eprintln!("  • {e}");
            }
            Err(format!("{path}: {} ошибок", report.errors.len()))
        }
        Err(e) => {
            eprintln!("{path}: не удалось прочитать: {e}");
            Err(format!("{path}: {e}"))
        }
    }
}

fn play_level(name: &str, state: State) -> bool {
    let mut game = GameSokoban::new(state);
    let mut params = RenderParams::new(name);

    loop {
        params.moves = game.moves();
        params.pushes = game.pushes();
        print!("\x1B[2J\x1B[1;1H");
        print!("{}", render(game.state(), &params));
        io::stdout().flush().unwrap();

        params.messages.clear(); // очищаем сообщения

        if game.is_solved() {
            println!(
                "\n\x1B[32mУровень «{name}» пройден за {} ходов!\x1B[0m",
                game.moves()
            );
            println!("Enter — следующий уровень, r — сброс уровня, q — выход.");
            print!("> ");
            io::stdout().flush().unwrap();
            match read_command() {
                Some(answer) if matches!(answer.trim(), "q" | "Q" | "й" | "Й") => return false,
                ome(answer) if matches!(answer.trim(), "r" | "R" | "р" | "Р") => {
                    game.reset();
                    continue;
                }
                Some(_) => return true,
                None => return false,
            };
        }

        print!("\n> ");
        io::stdout().flush().unwrap();
        let line = match read_command() {
            Some(line) => line,
            None => return false,
        };

        for (num, ch) in line.chars().enumerate() {
            if game.is_solved() {
                break;
            }
            match Direction::from_char(ch) {
                Some(dir) => {
                    if let StepOutcome::Blocked = game.step(dir) {
                        params.messages.push(format!(
                            "Итерация №{}: Невозможно сделать ход {}",
                            num + 1,
                            dir.name_ru()
                        ));
                    };
                }
                None => match ch.to_ascii_lowercase() {
                    'u' | 'о' => {
                        if game.undo() {
                            params
                                .messages
                                .push(format!("Итерация №{}: Отменён последний ход", num + 1));
                        } else {
                            params
                                .messages
                                .push(format!("Итерация №{}: Невозможно отменить ход", num + 1));
                        };
                    }
                    'r' | 'р' => {
                        game.reset();
                        params
                            .messages
                            .push(format!("Итерация №{}: Игра сброшена", num + 1));
                    }
                    'q' | 'й' => {
                        print!("Вы действительно хотите выйти? (y/n): ");
                        io::stdout().flush().unwrap();
                        match read_command() {
                            Some(answer)
                                if {
                                    let a = &answer.trim().to_lowercase();
                                    a.eq_ignore_ascii_case("y") || a.eq_ignore_ascii_case("д")
                                } =>
                            {
                                return false;
                            }
                            Some(_) => break,
                            None => return false,
                        }
                    }
                    other if !other.is_whitespace() => {
                        params.messages.push(format!(
                            "Итерация №{}: Неизвестная команда «{other}»",
                            num + 1,
                        ));
                    }
                    _ => {}
                },
            }
        }
    }
}

pub fn run_game(path: &str) -> Result<(), ConsoleError> {
    let set = load_levels(path)?;
    let title = set.metadata.title().unwrap_or(path).to_string();
    for (i, state) in set.levels.into_iter().enumerate() {
        let name = format!("{title} — уровень {}", i + 1);
        if !play_level(&name, state) {
            return Ok(());
        }
    }
    println!("Все уровни пройдены!");
    Ok(())
}
