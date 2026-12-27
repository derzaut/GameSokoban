// src/gui/mod.rs
mod board;
mod errors;
mod fx;
mod layout;
mod scene;
mod theme;

use ggez::conf::{NumSamples, WindowMode, WindowSetup};
use ggez::event::{self, EventHandler};
use ggez::graphics::{Canvas, Rect};
use ggez::input::keyboard::KeyInput;
use ggez::{Context, ContextBuilder, GameResult};
use winit::keyboard::{KeyCode, PhysicalKey};

use board::{LevelInfo, StaticLayer, build_static_layer, draw_dynamic_into};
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
use theme::{Kind, Theme};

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

//struct HudLayer {
//    mesh: Option<Mesh>,
//    texts: Vec<(Text, [f32; 2])>,
//    buttons: Vec<(Rect, Action)>,
//}

type StaticKey = (Kind, f32, f32, f32, bool, bool, usize); // (theme, w, h, zoom, grid, labels, current)
type HudKey = (
    Kind,
    f32,
    f32,
    usize,
    usize,
    usize,
    bool,
    bool,
    bool,
    bool,
    f32,
);

struct GuiApp {
    levels: Vec<Level>,
    game: GameSokoban,
    current: usize,

    theme: Theme,
    zoom: f32,
    grid: bool,
    labels: bool,

    vis: Vis,
    fx: Fx,
    layout: Layout,
    time: f32,
    kick: f32,
    goal_flash: f32,

    // кэш
    static_layer: Option<StaticLayer>,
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
            theme: Theme::of(Kind::Blueprint),
            zoom: 1.0,
            grid: true,
            labels: true,
            vis,
            fx: Fx::new(),
            layout: Layout::default(),
            time: 0.0,
            kick: 0.0,
            goal_flash: 0.0,
            static_layer: None,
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
            self.goal_flash = 0.0;
            self.vis = Vis::snap(self.game.state());
            self.fx.clear();
            self.static_dirty = None;
        }
    }

    fn step_dir(&mut self, dir: Direction) {
        let outcome = self.game.step(dir);
        // Точное знание: после толчка игрок стоит на месте ящика,
        // а ящик — на клетку дальше по направлению.
        let pushed_to = match outcome {
            StepOutcome::Moved { pushed: true } => {
                let (pr, pc) = self.game.state().player(); // (row, col)
                let (dr, dc) = dir.delta(); // (drow, dcol)
                Some((pc as isize + dc, pr as isize + dr)) // (col, row) — как в burst
            }
            _ => None,
        };
        self.after_move(outcome, pushed_to);
    }

    fn after_move(&mut self, outcome: StepOutcome, pushed_to: Option<(isize, isize)>) {
        match outcome {
            StepOutcome::Blocked => {
                self.kick = 1.0;
            }
            StepOutcome::Moved { pushed } => {
                let state = self.game.state();
                self.vis.retarget(state);

                if pushed {
                    if let Some((col, row)) = pushed_to {
                        let in_bounds = col >= 0
                            && row >= 0
                            && (row as usize) < state.height()
                            && (col as usize) < state.width();
                        if in_bounds
                            && matches!(state.row(row as usize)[col as usize], Tile::BoxOnGoal)
                        {
                            self.fx
                                .burst(col as f32, row as f32, self.theme.pal().crate_on_goal);
                            self.goal_flash = 1.0;
                        }
                    }
                }

                let solved = self.game.is_solved();
                if solved && !self.was_solved {
                    let p = self.theme.pal();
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
                self.theme = Theme::of(kind);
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

    fn draw_hud(&self, sc: &mut Scene, area: Rect) -> GameResult {
        let p = self.theme.pal();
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
        self.kick *= (-dt * 6.0).exp();
        self.goal_flash *= (-dt * 3.5).exp();
        if self.kick < 0.01 {
            self.kick = 0.0;
        }
        if self.goal_flash < 0.01 {
            self.goal_flash = 0.0;
        }
        self.vis.advance(dt);
        let rows = self.game.state().height() as f32;
        self.fx.step(dt, rows);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let (w, h) = ctx.gfx.drawable_size();
        // Создаём Canvas на весь экран и заливаем фоном
        let p = self.theme.pal();

        let hud_w = 320.0_f32.min(w * 0.35);
        let area_hud = Rect::new(w - hud_w, 0.0, hud_w, h);
        let area_board = Rect::new(0.0, 0.0, w - hud_w, h);

        let state = self.game.state();

        // --- инвалидация кэша ---
        let dirty_key = (
            self.theme.kind(),
            w,
            h,
            self.zoom,
            self.grid,
            self.labels,
            self.current,
        );
        if self.static_dirty != Some(dirty_key) {
            self.layout.recalculate(
                area_board,
                state.width(),
                state.height(),
                self.zoom,
                self.labels,
            );
            self.static_layer = Some(build_static_layer(
                ctx,
                &self.game,
                self.layout,
                self.theme,
                LevelInfo {
                    no: self.current + 1,
                    total: self.levels.len(),
                },
            )?);
            self.static_dirty = Some(dirty_key);
        }

        let mut canvas = Canvas::from_frame(ctx, p.paper);
        let shx = self.kick * 3.0 * (self.time * 61.0).sin();
        let shy = self.kick * 3.0 * (self.time * 47.0).cos();
        let off = [shx, shy];

        // 1. статика — трясётся (сетка, стены, буквы/номера/штамп)
        if let Some(layer) = &self.static_layer {
            layer.draw(&mut canvas, off);
        }

        // 2. динамика — трясётся (motes, цели, игрок, ящики, частицы)
        let mut dyn_sc = Scene::new();
        self.fx
            .draw_motes(&mut dyn_sc, area_board, self.theme.pal(), self.time)?;
        draw_dynamic_into(
            &mut dyn_sc,
            &self.game,
            &self.vis,
            self.layout,
            self.theme,
            self.time,
            self.goal_flash,
        )?;
        self.fx.draw_parts(&mut dyn_sc, &self.layout)?;
        dyn_sc.finish_at(ctx, &mut canvas, off)?;

        // 3. HUD — НЕ трясётся (панель справа, отдельная от поля)
        let mut hud_sc = Scene::new();
        self.draw_hud(&mut hud_sc, area_hud)?;
        hud_sc.finish(ctx, &mut canvas)?;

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
            PhysicalKey::Code(KeyCode::KeyT) => self.apply(Action::Theme(self.theme.kind().next())),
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
