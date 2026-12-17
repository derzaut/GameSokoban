// src/gui/mod.rs
mod errors;
use errors::GuiError;
use sokoban::game::{
    level::{Level, LevelMetadata, LevelSet},
    loads::load_levels,
    play::GameSokoban,
    state::{Direction, State, Tile},
};

use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, ContextBuilder, GameResult};
use winit::keyboard::{KeyCode, PhysicalKey};

struct GuiApp {
    levels: Vec<Level>, // было Vec<State>
    metadata: LevelMetadata,
    game: GameSokoban,
    current: usize,
}

impl GuiApp {
    pub fn new(_ctx: &mut Context, level_set: LevelSet) -> GuiApp {
        let levels = level_set.levels;
        let first_state = levels[0].state.clone();
        GuiApp {
            levels,
            metadata: level_set.metadata,
            game: GameSokoban::new(first_state),
            current: 0,
        }
    }
}

const TILE_SIZE: f32 = 32.0;

impl EventHandler for GuiApp {
    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, repeat: bool) -> GameResult {
        match input.event.physical_key {
            PhysicalKey::Code(KeyCode::KeyW) => {
                self.game.step(Direction::Up);
            }
            PhysicalKey::Code(KeyCode::KeyA) => {
                self.game.step(Direction::Left);
            }
            PhysicalKey::Code(KeyCode::KeyS) => {
                self.game.step(Direction::Down);
            }
            PhysicalKey::Code(KeyCode::KeyD) => {
                self.game.step(Direction::Right);
            }
            PhysicalKey::Code(KeyCode::KeyZ) => {
                self.game.undo();
            }
            PhysicalKey::Code(KeyCode::KeyR) => {
                self.game.reset();
            }
            PhysicalKey::Code(KeyCode::KeyQ) => {
                ctx.request_quit();
            }
            _ => {}
        }
        Ok(())
    }
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        // Логика игры (движение, проверка победы)
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        // Создаём Canvas на весь экран и заливаем фоном
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::WHITE);

        let state = self.game.state();
        let width = state.width();
        let height = state.height();
        let mut mesh_builder = graphics::MeshBuilder::new();
        for (i, tile) in state.tiles().enumerate() {
            let row = i / width;
            let col = i % width;
            let color = match tile {
                Tile::Wall => Color::from_rgb(30, 30, 30),
                Tile::Floor => Color::from_rgb(130, 130, 130),
                Tile::Box => Color::from_rgb(0, 15, 150),
                Tile::Goal => Color::from_rgb(240, 255, 75),
                Tile::Player => Color::from_rgb(200, 50, 50),
                Tile::PlayerOnGoal => Color::from_rgb(235, 198, 14),
                Tile::BoxOnGoal => Color::from_rgb(0, 186, 6),
            };
            mesh_builder.rectangle(
                graphics::DrawMode::fill(),
                graphics::Rect::new(
                    col as f32 * TILE_SIZE,
                    row as f32 * TILE_SIZE,
                    TILE_SIZE,
                    TILE_SIZE,
                ),
                color,
            )?;
        }
        let mesh_data = mesh_builder.build();
        let mesh = graphics::Mesh::from_data(ctx, mesh_data);
        canvas.draw(&mesh, graphics::DrawParam::default());
        // Завершаем кадр (аналог present)
        canvas.finish(ctx)
    }
}

pub fn run_game_gui(path: &str) -> Result<(), GuiError> {
    let levels_set = load_levels(path)?;
    let (mut ctx, event_loop) = ContextBuilder::new("sokoban", "Author").build()?;
    let game = GuiApp::new(&mut ctx, levels_set);
    event::run(ctx, event_loop, game)?;
    Ok(())
}
