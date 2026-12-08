mod render;
use render::render;
use sokoban::game::{
    GameSokoban,
    level::{parse_levels_iter, validate_levels},
    state::{Direction, State},
};
use std::io::{self, Write};

fn check_levels_file(path: &str) -> Result<(), String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("не удалось прочитать {path}: {e}"))?;

    if text.trim().is_empty() {
        return Err(format!("{path}: файл пуст"));
    }

    let errors = validate_levels(&text);
    if errors.is_empty() {
        let count = parse_levels_iter(&text).count();
        println!("{path}: OK, уровней — {count}");
        return Ok(());
    }

    eprintln!("{path}: найдено ошибок — {}", errors.len());
    for e in &errors {
        eprintln!("  • {e}");
    }
    Err(format!("{path}: {} ошибок", errors.len()))
}

fn play_level(name: &str, state: State) -> bool {
    let mut game = GameSokoban::new(state);
    let mut messages: Vec<String> = Vec::new();

    loop {
        print!("\x1B[2J\x1B[1;1H");
        print!(
            "{}",
            render(game.state(), name, game.moves(), game.pushes(), &messages)
        );
        io::stdout().flush().unwrap();

        messages.clear(); // очищаем сообщения

        if game.is_solved() {
            println!(
                "\n\x1B[32mУровень «{name}» пройден за {} ходов!\x1B[0m",
                game.moves()
            );
            println!("Enter — следующий уровень, q — выход.");
            print!("> ");
            io::stdout().flush().unwrap();
            let mut answer = String::new();
            io::stdin().read_line(&mut answer).unwrap();
            return !answer.trim().eq_ignore_ascii_case("q");
        }

        print!("\n> ");
        io::stdout().flush().unwrap();
        let mut line = String::new();
        io::stdin().read_line(&mut line).unwrap();

        for (num, ch) in line.chars().enumerate() {
            if game.is_solved() {
                break;
            }
            match ch.to_ascii_lowercase() {
                'w' => {
                    if !game.step(Direction::Up) {
                        messages.push(format!(
                            "Итерация №{}: Невозможно сделать ход вверх",
                            num + 1,
                        ));
                    }
                }
                's' => {
                    if !game.step(Direction::Down) {
                        messages.push(format!(
                            "Итерация №{}: Невозможно сделать ход вниз",
                            num + 1,
                        ));
                    }
                }
                'a' => {
                    if !game.step(Direction::Left) {
                        messages.push(format!(
                            "Итерация №{}: Невозможно сделать ход влево",
                            num + 1,
                        ));
                    }
                }
                'd' => {
                    if !game.step(Direction::Right) {
                        messages.push(format!(
                            "Итерация №{}: Невозможно сделать ход вправо",
                            num + 1,
                        ));
                    }
                }
                'u' => {
                    if game.undo() {
                        messages.push(format!("Итерация №{}: Отменён последний ход", num + 1));
                    } else {
                        messages.push(format!("Итерация №{}: Невозможно отменить ход", num + 1));
                    };
                }
                'r' => {
                    game.reset();
                    messages.push(format!("Итерация №{}: Игра сброшена", num + 1));
                }
                'q' => {
                    print!("Вы действительно хотите выйти? (y/n): ");
                    io::stdout().flush().unwrap();
                    let mut line_y_n = String::new();
                    io::stdin().read_line(&mut line_y_n).unwrap();

                    let response = line_y_n.trim();
                    if response.eq_ignore_ascii_case("y") {
                        return false; // Пользователь выбрал выход
                    }
                    break; // Пользователь решил продолжить игру
                }
                other if !other.is_whitespace() => {
                    messages.push(format!(
                        "Итерация №{}: Неизвестная команда «{other}»",
                        num + 1,
                    ));
                }
                _ => {}
            }
        }
    }
}

fn run_game(path: &str) {
    if let Err(e) = check_levels_file(path) {
        eprintln!("{e}");
        std::process::exit(1);
    }
    let text = std::fs::read_to_string(path).expect("на прошлом этапе уже проверили файл");
    let levels = parse_levels_iter(&text);
    for (number, res) in levels.enumerate() {
        match res {
            Ok(state) => {
                if !play_level(&format!("Уровень {}", number + 1), state) {
                    return;
                }
            }
            Err(e) => {
                eprintln!("Не удалось считать уровень {} по причине: {e}", number + 1);
                std::process::exit(1);
            }
        }
    }
    println!("Все уровни пройдены!");
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("check") => {
            let path = args.get(2).map(String::as_str).unwrap_or("levels.txt");
            if let Err(e) = check_levels_file(path) {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        Some(path) => {
            run_game(path);
        }
        _ => {
            // обычный запуск игры
            run_game("levels.txt");
        }
    }
}
