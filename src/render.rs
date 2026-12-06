use sokoban::game::state::State;

pub fn render(state: &State, name: &str, moves: usize) -> String {
    let mut out = String::from("\x1B[2J\x1B[1;1H");
    out.push_str(&format!("{name} — ходов: {moves}\n"));
    out.push_str("w/a/s/d — ход, u — отмена, r — заново, q — выход\n\n");

    // Идём по строкам: чтобы знать, где кончается строка, используем width()
    let w = state.width();
    for (i, t) in state.tiles().enumerate() {
        out.push(t.as_char());
        if (i + 1) % w == 0 {
            out.push('\n');
        }
    }
    out
}
