use sokoban::game::state::{State, Tile};

fn colored(t: Tile) -> String {
    let (s, color) = match t {
        Tile::Floor => (" ", ""),
        Tile::Wall => ("#", "90"),         // серый
        Tile::Goal => (".", "33"),         // жёлтый
        Tile::Box => ("$", "34"),          // синий
        Tile::BoxOnGoal => ("*", "32"),    // зелёный
        Tile::Player => ("@", "31"),       // красный
        Tile::PlayerOnGoal => ("+", "35"), // magenta
    };
    if color.is_empty() {
        s.to_string()
    } else {
        format!("\x1B[{color}m{s}\x1B[0m")
    }
}

pub struct RenderParams<'a> {
    pub name: &'a str,
    pub moves: usize,
    pub pushes: usize,
    pub messages: Vec<String>,
}

impl<'a> RenderParams<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            moves: 0,
            pushes: 0,
            messages: vec![],
        }
    }
}

pub fn render(state: &State, params: &RenderParams) -> String {
    let mut out = String::new();

    // Заголовок
    out.push_str(&format!("{}\n", params.name));

    // Легенда
    out.push_str(&format!(
        "Легенда: {} стена, {} цель, {} коробка, {} коробка на цели, {} игрок, {} игрок на цели\n\n",
        colored(Tile::Wall),
        colored(Tile::Goal),
        colored(Tile::Box),
        colored(Tile::BoxOnGoal),
        colored(Tile::Player),
        colored(Tile::PlayerOnGoal),
    ));

    // Поле
    let w = state.width();
    for (i, t) in state.tiles().enumerate() {
        out.push_str(&colored(t));
        if w > 0 && (i + 1) % w == 0 {
            out.push('\n');
        }
    }

    // Статус
    out.push_str(&format!(
        "\nХодов — {0}, Толканий — {1}\n",
        params.moves, params.pushes
    ));
    out.push_str("w/a/s/d — ход, u — отмена, r — заново, q — выход\n\n");
    if !params.messages.is_empty() {
        out.push('\n');
        for m in &params.messages {
            out.push_str(&format!("  • {m}\n"));
        }
    }
    out
}
