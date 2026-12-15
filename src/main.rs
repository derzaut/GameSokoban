mod console;
mod gui;
use crate::console::{check_levels_file, run_game};
use crate::gui::run_game_gui;

fn print_usage() {
    println!(
        "\
sokoban — консольная игра «Sokoban»

ИСПОЛЬЗОВАНИЕ:
    sokoban [ОПЦИИ] [ФАЙЛ]

АРГУМЕНТЫ:
    ФАЙЛ            путь к файлу уровней (по умолчанию: levels.txt)
                    поддерживаются plain-text (.txt) и XML/SLC (.slc, .sok, .xml)

ОПЦИИ:
    -h, --help      показать эту справку и выйти
    -v, --version   показать версию и выйти
    -c, --check     только проверить файл уровней, не запускать игру
                    (печатает все найденные ошибки)
    -g, --gui       графический интерфейс (не совместимо с -c(--check))

УПРАВЛЕНИЕ:
  Латинские буквы:
    w/a/s/d | W/A/S/D  ход (вверх/влево/вниз/вправо)
    u               отменить последний ход
    r               сбросить уровень (restart)
    q               выход (с подтверждением на уровне)

  Кириллица:
    ц/ф/ы/в | Ц/Ф/Ы/В  ход (вверх/влево/вниз/вправо)
    о/О               отменить последний ход
    р/Р               сбросить уровень (рестарт)
    й/Й               выход (с подтверждением на уровне)

На экране победы:
    Enter           следующий уровень
    q               выход

EOF (Ctrl+D / Ctrl+Z) в любом месте — выход из игры.

СИМВОЛЫ КАРТЫ:
      #  стена          .  цель            $  коробка
      *  коробка на цели                 @  игрок
      +  игрок на цели                   (пробел)  пол
    Коробок должно быть столько же, сколько целей.
    Ровно один игрок (@ или +). Сетка может быть неровной —
    короткие строки дополняются пробелами до максимальной ширины.

ФОРМАТ 1: PLAIN-TEXT (.txt)

    Уровни разделяются пустыми строками. Перед первым уровнем
    допускается шапка с метаданными — строки вида «Ключ: значение»:

        Title: My Levels
        Description: A small collection of Sokoban levels
        Author: John Doe
        Email: john.doe@example.com

        ####
        #@$.#
        ####

    Известные ключи: Title, Description, Author, Email.
    Остальные строки «Ключ: значение» в шапке сохраняются как есть.
    Строки «Title: N» между уровнями игнорируются (это разделители).

ФОРМАТ 2: XML / SLC (.slc, .sok, .xml)

    Формат SokobanLevels. Пример:

        <?xml version=\"1.0\" encoding=\"utf-8\"?>
        <SokobanLevels>
          <Title>My Levels</Title>
          <Description>A small collection of Sokoban levels</Description>
          <Author>John Doe</Author>
          <Email>john.doe@example.com</Email>
          <LevelCollection Copyright=\"John Doe\" MaxWidth=\"5\" MaxHeight=\"3\">
            <Level Id=\"1\" Width=\"5\" Height=\"3\">
              <L>#####</L>
              <L>#@$.#</L>
              <L>#####</L>
            </Level>
          </LevelCollection>
        </SokobanLevels>

    Метаданные: <Title>, <Description>, <Author>, <Email> (на верхнем уровне).
    Каждый <Level> содержит строки карты в <L>...</L>.
    Атрибуты Width/Height необязательны, но если заданы — проверяются
    на совпадение с фактическими размерами (короткие строки
    дополняются пробелами до Width).

    Формат определяется по содержимому файла (наличию «<?xml»),
    а не по расширению.

ПРОВЕРКА ФАЙЛА:

    sokoban --check levels.txt
    sokoban --check levels.slc

    Печатает все ошибки файла (не останавливается на первой):
    несовпадение коробок и целей, отсутствие/несколько игроков,
    неизвестные символы, неверные Width/Height в XML и т.п.

ПРИМЕРЫ:
    sokoban
    sokoban levels.txt
    sokoban levels.slc
    sokoban --check levels.txt
    sokoban --help"
    );
}

#[derive(Debug, PartialEq)]
enum Mode {
    Console,
    Gui,
    Check,
}

#[derive(Debug, PartialEq)]
enum Cli {
    Help,
    Version,
    Run { path: String, mode: Mode },
    Error(String),
}

fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Cli {
    let mut path: Option<String> = None;
    let mut check = false;
    let mut gui = false;
    for arg in args {
        match arg.as_str() {
            "-h" | "--help" => return Cli::Help,
            "-v" | "--version" => return Cli::Version,
            "-c" | "--check" => check = true,
            "-g" | "--gui" => gui = true, // TODO: gui mode.
            s if s.starts_with('-') => return Cli::Error(format!("неизвестный флаг `{s}`")),
            s => {
                if path.is_some() {
                    return Cli::Error(format!("лишний аргумент `{s}`"));
                }
                path = Some(s.to_string());
            }
        }
    }
    let mode = match (check, gui) {
        (true, true) => {
            return Cli::Error("нельзя использовать опции --check и --gui одновременно".into());
        }
        (true, false) => Mode::Check,
        (false, true) => Mode::Gui,
        (false, false) => Mode::Console,
    };
    Cli::Run {
        path: path.unwrap_or_else(|| "levels.txt".into()),
        mode,
    }
}

fn main() {
    match parse_args(std::env::args().skip(1)) {
        Cli::Help => {
            print_usage();
        }
        Cli::Version => {
            println!("sokoban {}", env!("CARGO_PKG_VERSION"));
        }
        Cli::Error(msg) => {
            eprintln!("sokoban: {msg}");
            eprintln!("Попробуйте `sokoban --help`.");
            std::process::exit(2);
        }
        Cli::Run { path, mode } => match mode {
            Mode::Console => {
                if let Err(e) = run_game(&path) {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
            Mode::Gui => {
                if let Err(e) = run_game_gui(&path) {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
            }
            Mode::Check => {
                if let Err(e) = check_levels_file(&path) {
                    eprintln!("{e}");
                    std::process::exit(1);
                }
                println!("Файл уровней корректен.");
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(xs: &[&str]) -> Vec<String> {
        xs.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn help_short_and_long() {
        assert_eq!(parse_args(args(&["-h"])), Cli::Help);
        assert_eq!(parse_args(args(&["--help"])), Cli::Help);
    }

    #[test]
    fn version() {
        assert_eq!(parse_args(args(&["--version"])), Cli::Version);
    }

    #[test]
    fn default_path() {
        assert_eq!(
            parse_args(args(&[])),
            Cli::Run {
                path: "levels.txt".into(),
                mode: Mode::Console,
            }
        );
    }

    #[test]
    fn explicit_path() {
        assert_eq!(
            parse_args(args(&["my.txt"])),
            Cli::Run {
                path: "my.txt".into(),
                mode: Mode::Console,
            }
        );
    }

    #[test]
    fn default_path_check() {
        assert_eq!(
            parse_args(args(&["--check"])),
            Cli::Run {
                path: "levels.txt".into(),
                mode: Mode::Check,
            }
        );
    }

    #[test]
    fn explicit_path_check() {
        assert_eq!(
            parse_args(args(&["my.txt", "--check"])),
            Cli::Run {
                path: "my.txt".into(),
                mode: Mode::Check,
            }
        );
    }

    #[test]
    fn default_path_gui() {
        assert_eq!(
            parse_args(args(&["--gui"])),
            Cli::Run {
                path: "levels.txt".into(),
                mode: Mode::Gui,
            }
        );
    }

    #[test]
    fn explicit_path_gui() {
        assert_eq!(
            parse_args(args(&["my.txt", "--gui"])),
            Cli::Run {
                path: "my.txt".into(),
                mode: Mode::Gui,
            }
        );
    }

    #[test]
    fn use_check_with_gui_error() {
        assert!(matches!(
            parse_args(args(&["--check", "--gui"])),
            Cli::Error(_),
        ));
    }

    #[test]
    fn unknown_flag_is_error() {
        assert!(matches!(parse_args(args(&["--nope"])), Cli::Error(_)));
    }

    #[test]
    fn extra_arg_is_error() {
        assert!(matches!(
            parse_args(args(&["a.txt", "b.txt"])),
            Cli::Error(_)
        ));
    }
}
