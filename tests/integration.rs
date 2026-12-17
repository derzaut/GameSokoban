use sokoban::game::{GameSokoban, loads::load_levels, state::Direction};

#[test]
fn full_level_can_be_solved() {
    let mut set = load_levels("tests/levels/01.txt").unwrap();
    let mut game = GameSokoban::new(set.levels.remove(0).state);
    // последовательность ходов, решающая уровень
    for d in [Direction::Right, Direction::Down] {
        game.step(d);
    }
    assert!(game.is_solved());
}
