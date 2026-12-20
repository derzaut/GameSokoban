// src/gui/mod.rs
mod board;
mod errors;
mod scene;
mod theme;

use ggez::conf::{NumSamples, WindowMode, WindowSetup};
use ggez::event::{self, EventHandler};
use ggez::graphics::{Canvas, DrawParam, Mesh, Rect};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, ContextBuilder, GameResult};
use winit::keyboard::{KeyCode, PhysicalKey};

use errors::GuiError;
use scene::Scene;
use sokoban::game::{
    level::{Level, LevelSet},
    loads::load_levels,
    play::GameSokoban,
    state::{Direction, State, StepOutcome},
};
use theme::{Kind, Pal, pal};

struct GuiApp {
    levels: Vec<Level>,
    game: GameSokoban,
    current: usize,
    time: f32,
    theme: Kind,
    kick: f32,

    // кэш
    board_mesh: Option<Mesh>,
    state_changed: bool,
    last_theme: Kind,
    last_size: (f32, f32),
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
            time: 0.0,
            kick: 0.0,
            theme: Kind::Blueprint,
            board_mesh: None,
            state_changed: true,
            last_theme: Kind::Blueprint,
            last_size: (0.0, 0.0),
        }
    }

    fn draw_hud(&self, sc: &mut Scene, area: Rect, p: Pal) -> GameResult {
        let (x, y, w, h) = (area.x, area.y, area.w, area.h);
        let text_size = 16.0;
        // 1. Фон панели — визуально отделяет HUD от поля
        sc.rfill(x, y, w, h, p.surface);

        // 2. Заголовок уровня
        let default_title = format!("Уровень {}", self.current + 1);
        let title = self
            .levels
            .get(self.current)
            .and_then(|l| l.title.as_deref())
            .unwrap_or(&default_title);
        sc.txt_lt(title, x + 16.0, y + 16.0, text_size, p.text);

        // 2.1 Количество уровней (текущий и всего)
        let num_levels = format!("{}/{}", self.current + 1, self.levels.len());
        sc.txt_lt(&num_levels, x + 16.0, y + 36.0, text_size, p.text);

        // 3. Счётчики
        let moves = format!("Ходов: {}", self.game.moves());
        let pushes = format!("Толчков: {}", self.game.pushes());

        sc.txt_lt(&moves, x + 16.0, y + 70.0, text_size, p.text);
        sc.txt_lt(&pushes, x + 16.0, y + 94.0, text_size, p.text);

        // 4. Статус победы
        if self.game.is_solved() {
            let text = if self.current < self.levels.len() - 1 {
                "Следующий уровень: Enter"
            } else {
                "Победа!"
            };
            sc.txt_lt(text, x + 16.0, y + 140.0, text_size, p.text);
        }
        // Информация по коллекции (если есть)

        // 5. Подсказка по управлению внизу
        sc.txt_lt(
            "W/A/S/D — ход   U — отмена\nR — сброс   Q — выход",
            x + 16.0,
            y + h - 60.0,
            text_size,
            p.text,
        );

        Ok(())
    }
}

impl EventHandler for GuiApp {
    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        let mut direction = None;
        match input.event.physical_key {
            PhysicalKey::Code(KeyCode::KeyW) => {
                direction = Some(Direction::Up);
            }
            PhysicalKey::Code(KeyCode::KeyA) => {
                direction = Some(Direction::Left);
            }
            PhysicalKey::Code(KeyCode::KeyS) => {
                direction = Some(Direction::Down);
            }
            PhysicalKey::Code(KeyCode::KeyD) => {
                direction = Some(Direction::Right);
            }
            PhysicalKey::Code(KeyCode::KeyU) => {
                self.game.undo();
                self.state_changed = true;
            }
            PhysicalKey::Code(KeyCode::KeyR) => {
                self.game.reset();
                self.state_changed = true;
            }
            PhysicalKey::Code(KeyCode::KeyQ) => {
                ctx.request_quit();
            }
            PhysicalKey::Code(KeyCode::Enter)
                if self.game.is_solved() && self.current < self.levels.len() - 1 =>
            {
                self.game = GameSokoban::new(self.levels[self.current + 1].state.clone());
                self.current += 1;
                self.state_changed = true;
            }
            PhysicalKey::Code(KeyCode::KeyT) => {
                self.theme = match self.theme {
                    Kind::Blueprint => Kind::Neon,
                    Kind::Neon => Kind::Loft,
                    Kind::Loft => Kind::Blueprint,
                }
            }
            _ => {}
        }
        if let Some(dir) = direction {
            match self.game.step(dir) {
                StepOutcome::Blocked => {
                    self.kick = 1.0;
                }
                StepOutcome::Moved { .. } => {
                    self.state_changed = true;
                }
            }
        }
        Ok(())
    }
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32().min(0.05);
        self.time += dt;
        self.kick *= (-dt * 5.0).exp();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let (w, h) = ctx.gfx.drawable_size();
        // Создаём Canvas на весь экран и заливаем фоном
        let p = pal(self.theme);
        let mut sc = Scene::default();

        let hud_w = 320.0_f32.min(w * 0.35);
        let area_hud = Rect::new(w - hud_w, 0.0, hud_w, h);
        let area_board = Rect::new(0.0, 0.0, w - hud_w, h);

        // --- инвалидация кэша ---
        let theme_changed = self.last_theme != self.theme;
        let size_changed = self.last_size != (w, h);
        if self.state_changed || theme_changed || size_changed || self.board_mesh.is_none() {
            self.board_mesh = board::build_board_mesh(ctx, &self.game, area_board, p, self.theme);
            self.state_changed = false;
            self.last_theme = self.theme;
            self.last_size = (w, h);
        }

        // --- рисуем кэш + kick-смещение через DrawParam ---
        let mut canvas = Canvas::from_frame(ctx, p.paper);
        let shx = self.kick * 3.0 * (self.time * 61.0).sin();
        let shy = self.kick * 3.0 * (self.time * 47.0).cos();
        if let Some(mesh) = &self.board_mesh {
            canvas.draw(mesh, DrawParam::default().dest([shx, shy]));
        }

        // --- HUD: один Scene (1 Mesh + текст) ---
        let mut sc = Scene::new();
        self.draw_hud(&mut sc, area_hud, p)?;
        sc.finish(ctx, &mut canvas)?;

        canvas.finish(ctx)
    }
}

pub fn run_game_gui(path: &str) -> Result<(), GuiError> {
    let levels_set = load_levels(path)?;
    let title = levels_set.metadata.title().unwrap_or("Sokoban");
    let (mut ctx, event_loop) = ContextBuilder::new("sokoban", "Author")
        .window_setup(
            WindowSetup::default()
                .title(title)
                .samples(NumSamples::Four),
        )
        .window_mode(WindowMode::default().resizable(true))
        .build()?;
    let game = GuiApp::new(&mut ctx, levels_set);
    event::run(ctx, event_loop, game)?;
    Ok(())
}
