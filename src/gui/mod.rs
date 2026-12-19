// src/gui/mod.rs
mod errors;
use errors::GuiError;
use sokoban::game::{
    level::{Level, LevelSet},
    loads::load_levels,
    play::GameSokoban,
    state::{Direction, Tile},
};

use ggez::conf::{WindowMode, WindowSetup};
use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, Text, TextFragment};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, ContextBuilder, GameResult};
use winit::keyboard::{KeyCode, PhysicalKey};

struct GuiApp {
    levels: Vec<Level>,
    game: GameSokoban,
    current: usize,
    dt: std::time::Duration,
}

impl GuiApp {
    pub fn new(_ctx: &mut Context, level_set: LevelSet) -> GuiApp {
        let levels = level_set.levels;
        let first_state = levels[0].state.clone();
        GuiApp {
            levels,
            //metadata: level_set.metadata,
            game: GameSokoban::new(first_state),
            current: 0,
            dt: std::time::Duration::new(0, 0),
        }
    }
    fn draw_board(
        &self,
        canvas: &mut graphics::Canvas,
        ctx: &mut Context,
        area: graphics::Rect,
    ) -> GameResult {
        let state = self.game.state();
        let cols = state.width() as f32;
        let rows = state.height() as f32;

        let margin = 10.0;
        let tile_size = ((area.w - 2.0 * margin) / cols)
            .min((area.h - 2.0 * margin) / rows)
            .max(8.0);

        let grid_w = tile_size * cols;
        let grid_h = tile_size * rows;
        let ox = area.x + (area.w - grid_w) / 2.0;
        let oy = area.y + (area.h - grid_h) / 2.0;

        let mut mesh_builder = graphics::MeshBuilder::new();
        for (i, tile) in state.tiles().enumerate() {
            let row = i / state.width();
            let col = i % state.width();
            let x = ox + col as f32 * tile_size;
            let y = oy + row as f32 * tile_size;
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
                graphics::Rect::new(x, y, tile_size, tile_size),
                color,
            )?;
        }
        let mesh_data = mesh_builder.build();
        let mesh = graphics::Mesh::from_data(ctx, mesh_data);
        canvas.draw(&mesh, graphics::DrawParam::default());
        let border = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::stroke(1.0),
            graphics::Rect::new(ox - 1.0, oy - 1.0, grid_w + 2.0, grid_h + 2.0),
            Color::from_rgb(90, 90, 102),
        )?;
        canvas.draw(&border, graphics::DrawParam::default());
        Ok(())
    }

    fn draw_hud(
        &self,
        canvas: &mut graphics::Canvas,
        ctx: &mut Context,
        area: graphics::Rect,
    ) -> GameResult {
        // 1. Фон панели — визуально отделяет HUD от поля
        let bg = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            area,
            Color::from_rgb(25, 25, 30),
        )?;
        canvas.draw(&bg, graphics::DrawParam::default());

        // 2. Заголовок уровня
        let default_title = format!("Уровень {}", self.current + 1);
        let title = self
            .levels
            .get(self.current)
            .and_then(|l| l.title.as_deref())
            .unwrap_or(&default_title);
        let title_text = Text::new(
            TextFragment::new(title.to_string())
                .scale(22.0)
                .color(Color::WHITE),
        );
        canvas.draw(
            &title_text,
            graphics::DrawParam::default().dest([area.x + 16.0, area.y + 16.0]),
        );
        // 2.1 Количество уровней (текущий и всего)
        let num_levels = format!("{}/{}", self.current + 1, self.levels.len());
        let num_text = Text::new(
            TextFragment::new(num_levels.to_string())
                .scale(18.0)
                .color(Color::WHITE),
        );
        canvas.draw(
            &num_text,
            graphics::DrawParam::default().dest([area.x + 16.0, area.y + 36.0]),
        );

        // 3. Счётчики
        let moves = format!("Ходов: {}", self.game.moves());
        let pushes = format!("Толчков: {}", self.game.pushes());
        let moves_text = Text::new(
            TextFragment::new(moves)
                .scale(16.0)
                .color(Color::from_rgb(120, 120, 120)),
        );
        let pushes_text = Text::new(
            TextFragment::new(pushes)
                .scale(16.0)
                .color(Color::from_rgb(120, 120, 120)),
        );
        canvas.draw(
            &moves_text,
            graphics::DrawParam::default().dest([area.x + 16.0, area.y + 70.0]),
        );
        canvas.draw(
            &pushes_text,
            graphics::DrawParam::default().dest([area.x + 16.0, area.y + 94.0]),
        );

        // 4. Статус победы
        if self.game.is_solved() {
            let text = if self.current < self.levels.len() - 1 {
                "Следующий уровень: Enter"
            } else {
                "Победа!"
            };
            let win = Text::new(
                TextFragment::new(text)
                    .scale(18.0)
                    .color(Color::from_rgb(100, 230, 130)),
            );
            canvas.draw(
                &win,
                graphics::DrawParam::default().dest([area.x + 16.0, area.y + 140.0]),
            );
        }
        // Информация по коллекции (если есть)

        // 5. Подсказка по управлению внизу
        let hint = Text::new(
            TextFragment::new("W/A/S/D — ход   U — отмена\nR — сброс   Q — выход")
                .scale(13.0)
                .color(Color::from_rgb(130, 130, 140)),
        );
        canvas.draw(
            &hint,
            graphics::DrawParam::default().dest([area.x + 16.0, area.y + area.h - 60.0]),
        );

        Ok(())
    }
}

impl EventHandler for GuiApp {
    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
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
            PhysicalKey::Code(KeyCode::KeyU) => {
                self.game.undo();
            }
            PhysicalKey::Code(KeyCode::KeyR) => {
                self.game.reset();
            }
            PhysicalKey::Code(KeyCode::KeyQ) => {
                ctx.request_quit();
            }
            PhysicalKey::Code(KeyCode::Enter)
                if self.game.is_solved() && self.current < self.levels.len() - 1 =>
            {
                self.game = GameSokoban::new(self.levels[self.current + 1].state.clone());
                self.current += 1;
            }
            _ => {}
        }
        Ok(())
    }
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        self.dt = ctx.time.delta();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        // Создаём Canvas на весь экран и заливаем фоном
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::from_rgb(15, 15, 20));

        let (w, h) = ctx.gfx.drawable_size();
        let hud_w = 320.0_f32.min(w * 0.35);
        let area_hud = graphics::Rect::new(w - hud_w, 0.0, hud_w, h);
        let area_board = graphics::Rect::new(0.0, 0.0, w - hud_w, h);

        self.draw_board(&mut canvas, ctx, area_board)?;
        self.draw_hud(&mut canvas, ctx, area_hud)?;

        // Завершаем кадр (аналог present)
        canvas.finish(ctx)
    }
}

pub fn run_game_gui(path: &str) -> Result<(), GuiError> {
    let levels_set = load_levels(path)?;
    let title = levels_set.metadata.title().unwrap_or("Sokoban");
    let (mut ctx, event_loop) = ContextBuilder::new("sokoban", "Author")
        .window_setup(WindowSetup::default().title(title))
        .window_mode(WindowMode::default().resizable(true))
        .build()?;
    let game = GuiApp::new(&mut ctx, levels_set);
    event::run(ctx, event_loop, game)?;
    Ok(())
}
