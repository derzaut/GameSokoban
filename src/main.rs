mod render;
use std::io::{self, Write};
use render::render;
use sokoban::game::{
    GameSokoban,
    state::{State, Direction},
    level::parse_levels_iter,
};

fn play_level(name: &str, state: State) -> bool {
    let mut game = GameSokoban::new(state);

    loop {
        print!("{}", render(game.state(), name, game.moves()));
        io::stdout().flush().unwrap();

        if game.is_solved() {
            println!("Уровень «{name}» пройден за {} ходов!", game.moves());
            println!("Enter — следующий уровень, q — выход.");
            let mut answer = String::new();
            io::stdin().read_line(&mut answer).unwrap();
            return !answer.trim().eq_ignore_ascii_case("q");
        }

        let mut line = String::new();
        if io::stdin().read_line(&mut line).unwrap_or(0) == 0 {
            return false; // поток закрылся, выходим
        }

        for ch in line.chars() {
            match ch.to_ascii_lowercase() {
                'w' => {
                    game.step(Direction::Up);
                }
                's' => {
                    game.step(Direction::Down);
                }
                'a' => {
                    game.step(Direction::Left);
                }
                'd' => {
                    game.step(Direction::Right);
                }
                'u' => {
                    game.undo();
                }
                'r' => {
                    game.reset();
                }
                'q' => return false,
                _ => {}
            }
        }
    }
}

fn main() {
    let text = std::fs::read_to_string("levels.txt").unwrap();
    let mut levels = parse_levels_iter(&text);
    for (number, res) in levels.enumerate() {
        match res{
            Ok(state) => if !play_level("Уровень {number}", state) {
                return;
            }
            Err(e)    => eprintln!("{e}"),
        }

    }
    println!("Все уровни пройдены!");
}
