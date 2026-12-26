// src/gui/mod.rs
mod board;
mod errors;
mod fx;
mod layout;
mod scene;
mod theme;

use ggez::conf::{NumSamples, WindowMode, WindowSetup};
use ggez::event::{self, EventHandler};
use ggez::graphics::{Canvas, DrawParam, Mesh, Rect};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, ContextBuilder, GameResult};
use winit::keyboard::{KeyCode, PhysicalKey};

use board::draw_dynamic_into;
use errors::GuiError;
use fx::{Fx, Vis};
use layout::Layout;
use scene::Scene;
use sokoban::game::{
    level::{Level, LevelSet},
    loads::load_levels,
    play::GameSokoban,
    state::{Direction, StepOutcome, Tile},
};
use theme::{Kind, Pal, pal};

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Undo,
    Reset,
    Next,
    Theme(Kind),
    ZoomIn,
    ZoomOut,
    Grid,
    Labels,
}

type StaticKey = (Kind, f32, f32, f32, bool, bool, usize); // (theme, w, h, zoom, grid, labels, current)
//type HudKey = (Kind, f32, f32, usize, usize, usize, bool, bool, bool, bool, f32);

struct GuiApp {
    levels: Vec<Level>,
    game: GameSokoban,
    current: usize,

    theme: Kind,
    zoom: f32,
    grid: bool,
    labels: bool,

    vis: Vis,
    fx: Fx,
    layout: Layout,
    time: f32,
    kick: f32,

    // кэш
    static_mesh: Option<Mesh>,
    static_dirty: Option<StaticKey>,
    was_solved: bool,
}

impl GuiApp {
    pub fn new(_ctx: &mut Context, level_set: LevelSet) -> GuiApp {
        let levels = level_set.levels;
        let first_state = levels[0].state.clone();
        let vis = Vis::snap(&first_state);
        GuiApp {
            levels,
            game: GameSokoban::new(first_state),
            current: 0,
            theme: Kind::Blueprint,
            zoom: 1.0,
            grid: true,
            labels: true,
            vis,
            fx: Fx::new(),
            layout: Layout::default(),
            time: 0.0,
            kick: 0.0,
            static_mesh: None,
            static_dirty: None,
            was_solved: false,
        }
    }

    fn has_next(&self) -> bool {
        self.current + 1 < self.levels.len()
    }

    fn load_level(&mut self, index: usize) {
        if let Some(level) = self.levels.get(index) {
            self.game = GameSokoban::new(level.state.clone());
            self.current = index;
            self.time = 0.0;
            self.kick = 0.6;
            self.vis = Vis::snap(self.game.state());
            self.fx.clear();
            self.static_dirty = None;
        }
    }

    fn step_dir(&mut self, dir: Direction) {
        let outcome = self.game.step(dir);
        self.after_move(outcome);
    }

    fn after_move(&mut self, outcome: StepOutcome) {
        match outcome {
            StepOutcome::Blocked => {
                self.kick = 1.0;
            }
            StepOutcome::Moved { pushed } => {
                let state = self.game.state();
                let moved = self.vis.retarget(state);
                if pushed {
                    if let Some((col, row)) = moved {
                        let (r, c) = (row as usize, col as usize);
                        let on_goal = r < state.height()
                            && c < state.width()
                            && matches!(state.row(r)[c], Tile::BoxOnGoal);
                        if on_goal {
                            self.fx.burst(col, row, pal(self.theme).crate_on_goal);
                        }
                    }
                }
                let solved = self.game.is_solved();
                if solved && !self.was_solved {
                    let p = pal(self.theme);
                    self.fx.confetti(
                        self.layout.cols as f32,
                        &[p.accent, p.crate_, p.good, p.ink],
                    );
                    self.kick = 1.0;
                }
                self.was_solved = solved;
            }
        }
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::Undo => {
                if self.game.undo() {
                    self.vis.retarget(self.game.state());
                };
            }
            Action::Reset => {
                self.game.reset();
                self.vis = Vis::snap(self.game.state());
                self.fx.clear();
                self.was_solved = false;
                self.kick = 0.5;
            }
            Action::Next => {
                if self.has_next() {
                    self.load_level(self.current + 1);
                }
            }
            Action::Theme(kind) => {
                self.theme = kind;
            }
            Action::ZoomIn => {
                self.zoom = (self.zoom + 0.1).min(2.0);
                self.kick = 0.1;
            }
            Action::ZoomOut => {
                self.zoom = (self.zoom - 0.1).max(0.5);
                self.kick = 0.1;
            }
            Action::Grid => {
                self.grid = !self.grid;
            }
            Action::Labels => {
                self.labels = !self.labels;
            }
        }
    }

    fn draw_hud(&self, sc: &mut Scene, area: Rect, p: Pal) -> GameResult {
        let (x, y, w, h) = (area.x, area.y, area.w, area.h);
        let text_size = 16.0;
        // 1. Фон панели — визуально отделяет HUD от поля
        sc.rfill(x, y, w, h, p.surface)?;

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
            let text = if self.current + 1 < self.levels.len() {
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
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32().min(0.05);
        self.time += dt;
        self.kick *= (-dt * 5.0).exp();
        if self.kick < 0.01 {
            self.kick = 0.0;
        }
        self.vis.advance(dt);
        let rows = self.game.state().height() as f32;
        self.fx.step(dt, rows);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let (w, h) = ctx.gfx.drawable_size();
        // Создаём Canvas на весь экран и заливаем фоном
        let p = pal(self.theme);

        let hud_w = 320.0_f32.min(w * 0.35);
        let area_hud = Rect::new(w - hud_w, 0.0, hud_w, h);
        let area_board = Rect::new(0.0, 0.0, w - hud_w, h);

        let state = self.game.state();

        // --- инвалидация кэша ---
        let dirty_key = (
            self.theme,
            w,
            h,
            self.zoom,
            self.grid,
            self.labels,
            self.current,
        );
        if self.static_dirty != Some(dirty_key) {
            self.layout
                .recalculate(area_board, state.width(), state.height(), self.zoom, true);
            self.static_mesh = Some(board::build_static_mesh(
                ctx,
                &self.game,
                self.layout,
                p,
                self.theme,
            )?);
            self.static_dirty = Some(dirty_key);
        }

        // --- рисуем кэш + kick-смещение через DrawParam ---
        let mut canvas = Canvas::from_frame(ctx, p.paper);
        let shx = self.kick * 3.0 * (self.time * 61.0).sin();
        let shy = self.kick * 3.0 * (self.time * 47.0).cos();
        if let Some(mesh) = &self.static_mesh {
            canvas.draw(mesh, DrawParam::default().dest([shx, shy]));
        }

        // --- HUD: один Scene (1 Mesh + текст) ---
        let mut sc = Scene::new();
        self.fx.draw_motes(&mut sc, area_board, p, self.time)?;
        draw_dynamic_into(
            &mut sc,
            &self.game,
            &self.vis,
            self.layout,
            p,
            self.theme,
            self.time,
        )?;
        self.fx.draw_parts(&mut sc, &self.layout)?;
        self.draw_hud(&mut sc, area_hud, p)?;
        sc.finish(ctx, &mut canvas)?;

        canvas.finish(ctx)
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        let dir = match input.event.physical_key {
            PhysicalKey::Code(KeyCode::KeyW | KeyCode::ArrowUp) => Some(Direction::Up),
            PhysicalKey::Code(KeyCode::KeyS | KeyCode::ArrowDown) => Some(Direction::Down),
            PhysicalKey::Code(KeyCode::KeyA | KeyCode::ArrowLeft) => Some(Direction::Left),
            PhysicalKey::Code(KeyCode::KeyD | KeyCode::ArrowRight) => Some(Direction::Right),
            _ => None,
        };
        if let Some(d) = dir {
            self.step_dir(d);
            return Ok(());
        }
        match input.event.physical_key {
            PhysicalKey::Code(KeyCode::KeyU | KeyCode::KeyZ) => self.apply(Action::Undo),
            PhysicalKey::Code(KeyCode::KeyR) => self.apply(Action::Reset),
            PhysicalKey::Code(KeyCode::Enter | KeyCode::KeyN) => {
                if self.game.is_solved() {
                    self.apply(Action::Next);
                }
            }
            PhysicalKey::Code(KeyCode::KeyT) => self.apply(Action::Theme(self.theme.next())),
            PhysicalKey::Code(KeyCode::KeyG) => self.apply(Action::Grid),
            PhysicalKey::Code(KeyCode::KeyL) => self.apply(Action::Labels),
            PhysicalKey::Code(KeyCode::Equal | KeyCode::NumpadAdd) => self.apply(Action::ZoomIn),
            PhysicalKey::Code(KeyCode::Minus | KeyCode::NumpadSubtract) => {
                self.apply(Action::ZoomOut)
            }
            PhysicalKey::Code(KeyCode::KeyQ | KeyCode::Escape) => ctx.request_quit(),
            _ => {}
        }
        Ok(())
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
        .window_mode(
            WindowMode::default()
                .dimensions(1180.0, 780.0)
                .resizable(true),
        )
        .build()?;
    let game = GuiApp::new(&mut ctx, levels_set);
    event::run(ctx, event_loop, game)?;
    Ok(())
}
