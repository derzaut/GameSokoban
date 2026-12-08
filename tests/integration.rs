use sokoban::game::{GameSokoban, level::parse_levels, state::Direction};

#[test]
fn full_level_can_be_solved() {
    let text = std::fs::read_to_string("tests/levels/01.txt").unwrap();
    let mut levels = parse_levels(&text).unwrap();
    let mut game = GameSokoban::new(levels.remove(0));
    // последовательность ходов, решающая уровень
    for d in [Direction::Right, Direction::Down] {
        game.step(d);
    }
    assert!(game.is_solved());
}
