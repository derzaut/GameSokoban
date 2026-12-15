use ggez::conf;
use ggez::event::{self, EventHandler};
use ggez::graphics::{Canvas, Color, DrawMode, DrawParam, Mesh, Rect, Text, TextFragment};
use ggez::input::mouse::MouseButton;
use ggez::mint::Point2;
use ggez::{Context, ContextBuilder, GameResult};

const TAU: f32 = std::f32::consts::TAU;

/* ---------- уровень (только для отрисовки) ---------- */
const LEVEL: &[&str] = &[
    "#########",
    "#   #   #",
    "# $ # . #",
    "#   #   #",
    "# $   . #",
    "#   #   #",
    "# @ #   #",
    "#########",
];

/* ---------- темы ---------- */
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Blueprint, Neon, Loft }
св
#[derive(Clone, Copy)]
struct Pal {
    paper: Color, ink: Color, faint: Color, grid: Color, wall: Color, hatch: Color,
    goal: Color, crate_: Color, player: Color, accent: Color, on_accent: Color,
    surface: Color, inset: Color, border: Color, text: Color, muted: Color,
}
fn rgb(r: f32, g: f32, b: f32) -> Color { Color::new(r, g, b, 1.0) }
fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color { Color::new(r, g, b, a) }
fn alpha(c: Color, a: f32) -> Color { rgba(c.r, c.g, c.b, a) }

fn pal(k: Kind) -> Pal {
    match k {
        Kind::Blueprint => Pal {
            paper: rgb(0.071, 0.235, 0.494), ink: rgb(0.88, 0.94, 1.0),
            faint: rgba(0.86, 0.93, 1.0, 0.06), grid: rgba(0.86, 0.93, 1.0, 0.13),
            wall: rgba(0.90, 0.95, 1.0, 0.92), hatch: rgba(0.86, 0.93, 1.0, 0.30),
            goal: rgb(0.62, 0.85, 1.0), crate_: rgb(1.0, 0.79, 0.30),
            player: rgb(0.95, 0.97, 1.0), accent: rgb(0.62, 0.85, 1.0),
            on_accent: rgb(0.03, 0.15, 0.31), surface: rgb(0.050, 0.170, 0.380),
            inset: rgb(0.040, 0.140, 0.330), border: rgba(0.75, 0.86, 1.0, 0.30),
            text: rgb(0.92, 0.95, 1.0), muted: rgb(0.62, 0.73, 0.91),
        },
        Kind::Neon => Pal {
            paper: rgb(0.043, 0.055, 0.10), ink: rgb(0.91, 0.93, 1.0),
            faint: rgba(0.50, 0.60, 1.0, 0.06), grid: rgba(0.50, 0.60, 1.0, 0.10),
            wall: rgb(0.17, 0.22, 0.40), hatch: rgba(0.13, 0.83, 0.93, 0.50),
            goal: rgb(0.13, 0.83, 0.93), crate_: rgb(1.0, 0.69, 0.13),
            player: rgb(0.90, 0.92, 1.0), accent: rgb(0.13, 0.83, 0.93),
            on_accent: rgb(0.02, 0.07, 0.10), surface: rgb(0.067, 0.090, 0.180),
            inset: rgb(0.050, 0.070, 0.140), border: rgb(0.16, 0.21, 0.38),
            text: rgb(0.91, 0.93, 1.0), muted: rgb(0.55, 0.58, 0.72),
        },
        Kind::Loft => Pal {
            paper: rgb(0.937, 0.890, 0.796), ink: rgb(0.23, 0.17, 0.12),
            faint: rgba(0.55, 0.42, 0.25, 0.10), grid: rgba(0.55, 0.42, 0.25, 0.18),
            wall: rgb(0.63, 0.49, 0.28), hatch: rgba(0.54, 0.42, 0.24, 0.50),
            goal: rgb(0.49, 0.61, 0.42), crate_: rgb(0.78, 0.54, 0.27),
            player: rgb(0.78, 0.37, 0.24), accent: rgb(0.78, 0.37, 0.24),
            on_accent: rgb(0.98, 0.95, 0.89), surface: rgb(0.980, 0.953, 0.890),
            inset: rgb(0.960, 0.920, 0.840), border: rgb(0.85, 0.77, 0.61),
            text: rgb(0.23, 0.17, 0.12), muted: rgb(0.54, 0.45, 0.33),
        },
    }
}

/* ---------- состояние ---------- */
#[derive(Clone, Copy, PartialEq)]
enum Action { Theme(Kind), Grid, Labels, Ghost, Reset }
#[derive(Clone, Copy, PartialEq)]
enum SliderId { Scale, Stroke }
#[derive(Clone, Copy)]
enum Ax { L, C, R }
#[derive(Clone, Copy)]
enum Ay { T, C }

struct Mote { x: f32, y: f32, v: f32, s: f32, tw: f32 }
fn hash(n: f32) -> f32 { let s = (n * 127.1).sin() * 43758.5453; s - s.floor() }

struct State {
    kind: Kind, grid: bool, labels: bool, ghost: bool, scale: f32, stroke_w: f32,
    time: f32, kick: f32, mouse: (f32, f32), dragging: Option<SliderId>,
    buttons: Vec<(Rect, Action)>, sliders: Vec<(Rect, SliderId)>, motes: Vec<Mote>,
}
impl State {
    fn new() -> Self {
        let motes = (0..26).map(|i| {
            let i = i as f32;
            Mote { x: hash(i), y: hash(i + 50.0), v: 0.02 + hash(i + 90.0) * 0.05,
                   s: 0.8 + hash(i + 130.0) * 1.7, tw: hash(i + 170.0) * TAU }
        }).collect();
        Self {
            kind: Kind::Blueprint, grid: true, labels: true, ghost: false,
            scale: 1.0, stroke_w: 1.0, time: 0.0, kick: 0.0, mouse: (-1.0, -1.0),
            dragging: None, buttons: Vec::new(), sliders: Vec::new(), motes,
        }
    }
    fn apply(&mut self, a: Action) {
        match a {
            Action::Theme(k) => self.kind = k,
            Action::Grid => self.grid = !self.grid,
            Action::Labels => self.labels = !self.labels,
            Action::Ghost => self.ghost = !self.ghost,
            Action::Reset => {
                self.kind = Kind::Blueprint; self.grid = true; self.labels = true;
                self.ghost = false; self.scale = 1.0; self.stroke_w = 1.0;
            }
        }
        self.kick = 1.0;
    }
    fn set_slider(&mut self, id: SliderId, x: f32, r: Rect) {
        let t = ((x - r.x) / r.w).clamp(0.0, 1.0);
        match id {
            SliderId::Scale => self.scale = 0.6 + t * 0.8,
            SliderId::Stroke => self.stroke_w = 0.6 + t * 1.4,
        }
    }
}
fn in_rect(r: Rect, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

/* ---------- сцена: собираем меши и текст, потом рисуем ---------- */
#[derive(Default)]
struct Scene { meshes: Vec<(Mesh, DrawParam)>, texts: Vec<(Text, DrawParam)> }
impl Scene {
    fn push(&mut self, m: Mesh) { self.meshes.push((m, DrawParam::default())); }

    fn rfill(&mut self, ctx: &mut Context, x: f32, y: f32, w: f32, h: f32, c: Color) -> GameResult {
        self.push(Mesh::new_rectangle(ctx, DrawMode::fill(), Rect::new(x, y, w, h), c)?); Ok(())
    }
    fn rstroke(&mut self, ctx: &mut Context, x: f32, y: f32, w: f32, h: f32, lw: f32, c: Color) -> GameResult {
        self.push(Mesh::new_rectangle(ctx, DrawMode::stroke(lw), Rect::new(x, y, w, h), c)?); Ok(())
    }
    fn rrfill(&mut self, ctx: &mut Context, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) -> GameResult {
        self.push(Mesh::new_rounded_rectangle(ctx, DrawMode::fill(), Rect::new(x, y, w, h), r, c)?); Ok(())
    }
    fn rrstroke(&mut self, ctx: &mut Context, x: f32, y: f32, w: f32, h: f32, r: f32, lw: f32, c: Color) -> GameResult {
        self.push(Mesh::new_rounded_rectangle(ctx, DrawMode::stroke(lw), Rect::new(x, y, w, h), r, c)?); Ok(())
    }
    fn cfill(&mut self, ctx: &mut Context, cx: f32, cy: f32, r: f32, c: Color) -> GameResult {
        self.push(Mesh::new_circle(ctx, DrawMode::fill(), Point2 { x: cx, y: cy }, r, 0.5, c)?); Ok(())
    }
    fn cstroke(&mut self, ctx: &mut Context, cx: f32, cy: f32, r: f32, lw: f32, c: Color) -> GameResult {
        self.push(Mesh::new_circle(ctx, DrawMode::stroke(lw), Point2 { x: cx, y: cy }, r, 0.5, c)?); Ok(())
    }
    fn line(&mut self, ctx: &mut Context, x1: f32, y1: f32, x2: f32, y2: f32, lw: f32, c: Color) -> GameResult {
        self.push(Mesh::new_line(ctx, &[Point2 { x: x1, y: y1 }, Point2 { x: x2, y: y2 }], lw, c)?); Ok(())
    }
    fn poly(&mut self, ctx: &mut Context, pts: &[(f32, f32)], c: Color) -> GameResult {
        let p: Vec<Point2<f32>> = pts.iter().map(|&(x, y)| Point2 { x, y }).collect();
        self.push(Mesh::new_polygon(ctx, DrawMode::fill(), &p, c)?); Ok(())
    }
    fn dash_circle(&mut self, ctx: &mut Context, cx: f32, cy: f32, r: f32, lw: f32, c: Color, phase: f32) -> GameResult {
        let n = 14;
        for i in 0..n {
            let a0 = phase + (i as f32 / n as f32) * TAU;
            let a1 = a0 + (TAU / n as f32) * 0.55;
            self.line(ctx, cx + a0.cos() * r, cy + a0.sin() * r, cx + a1.cos() * r, cy + a1.sin() * r, lw, c)?;
        }
        Ok(())
    }
    fn dash_rect(&mut self, ctx: &mut Context, x: f32, y: f32, w: f32, h: f32, lw: f32, c: Color, d: f32) -> GameResult {
        let mut xx = x;
        while xx < x + w { let xe = (xx + d).min(x + w);
            self.line(ctx, xx, y, xe, y, lw, c)?; self.line(ctx, xx, y + h, xe, y + h, lw, c)?; xx = xe + d; }
        let mut yy = y;
        while yy < y + h { let ye = (yy + d).min(y + h);
            self.line(ctx, x, yy, x, ye, lw, c)?; self.line(ctx, x + w, yy, x + w, ye, lw, c)?; yy = ye + d; }
        Ok(())
    }
    fn txt(&mut self, ctx: &mut Context, s: &str, x: f32, y: f32, size: f32, c: Color, ax: Ax, ay: Ay) -> GameResult {
        let t = Text::new(TextFragment::new(s.to_string()).color(c).scale(size));
        let b = t.measure(ctx)?;
        let dx = match ax { Ax::L => 0.0, Ax::C => -b.x * 0.5, Ax::R => -b.x };
        let dy = match ay { Ay::T => 0.0, Ay::C => -b.y * 0.5 };
        self.texts.push((t, DrawParam::default().dest([x + dx, y + dy]))); Ok(())
    }
}

/* ---------- отрисовка поля ---------- */
fn draw_board(
    ctx: &mut Context, sc: &mut Scene, st: &State, p: Pal,
    bx: f32, by: f32, bw: f32, bh: f32,
) -> GameResult {
    let cols = LEVEL[0].len() as f32;
    let rows = LEVEL.len() as f32;
    let pad = if st.labels { 36.0 } else { 22.0 };
    let zoom = 1.0 + st.kick * 0.02;
    let tile = (((bw - pad * 2.0) / cols).min((bh - pad * 2.0) / rows)).min(80.0) * st.scale * zoom;
    let shx = st.kick * 3.0 * (st.time * 61.0).sin();
    let shy = st.kick * 3.0 * (st.time * 47.0).cos();
    let ox = bx + (bw - tile * cols) / 2.0 + shx;
    let oy = by + (bh - tile * rows) / 2.0 + shy;
    let sw = st.stroke_w;
    let t = st.time;

    match st.kind {
        Kind::Blueprint => {
            sc.rfill(ctx, bx, by, bw, bh, p.surface)?;
            if st.grid {
                for i in 0..=cols as usize {
                    let x = ox + i as f32 * tile;
                    sc.line(ctx, x, oy, x, oy + tile * rows, 1.0, p.grid)?;
                }
                for i in 0..=rows as usize {
                    let y = oy + i as f32 * tile;
                    sc.line(ctx, ox, y, ox + tile * cols, y, 1.0, p.grid)?;
                }
            }
            sc.rstroke(ctx, ox, oy, tile * cols, tile * rows, 2.0 * sw, p.ink)?;
            sc.rstroke(ctx, ox - 5.0, oy - 5.0, tile * cols + 10.0, tile * rows + 10.0, 1.0, p.border)?;
        }
        Kind::Neon => {
            sc.rrfill(ctx, bx, by, bw, bh, 12.0, p.surface)?;
            sc.rrstroke(ctx, bx, by, bw, bh, 12.0, 1.5, p.border)?;
            if st.grid {
                for i in 0..=cols as usize {
                    let x = ox + i as f32 * tile;
                    sc.line(ctx, x, oy, x, oy + tile * rows, 1.0, p.faint)?;
                }
                for i in 0..=rows as usize {
                    let y = oy + i as f32 * tile;
                    sc.line(ctx, ox, y, ox + tile * cols, y, 1.0, p.faint)?;
                }
            }
        }
        Kind::Loft => {
            sc.rrfill(ctx, bx, by, bw, bh, 14.0, p.surface)?;
            for y in 0..rows as usize {
                let c = if y % 2 == 0 { p.paper } else { rgb(p.paper.r * 0.96, p.paper.g * 0.95, p.paper.b * 0.93) };
                sc.rfill(ctx, ox, oy + y as f32 * tile, tile * cols, tile, c)?;
                sc.line(ctx, ox, oy + y as f32 * tile, ox + tile * cols, oy + y as f32 * tile, 1.0, p.grid)?;
            }
            sc.rrstroke(ctx, bx, by, bw, bh, 14.0, 1.5, p.border)?;
        }
    }

    for m in &st.motes {
        let a = 0.05 + 0.08 * (t * 1.3 + m.tw).sin();
        sc.cfill(ctx, bx + m.x * bw, by + m.y * bh, m.s, alpha(p.accent, a.max(0.0)))?;
    }

    for (y, line) in LEVEL.iter().enumerate() {
        for (x, ch) in line.chars().enumerate() {
            let px = ox + x as f32 * tile;
            let py = oy + y as f32 * tile;
            match ch {
                '#' => wall(ctx, sc, st.kind, p, px, py, tile, sw)?,
                '.' => goal(ctx, sc, st.kind, p, px, py, tile, sw, t)?,
                '$' => crate_(ctx, sc, st.kind, p, px, py, tile, st.ghost, sw)?,
                '@' => player(ctx, sc, st.kind, p, px, py, tile, st.ghost, sw, t)?,
                _ => {}
            }
        }
    }

    if st.labels {
        let letters = "ABCDEFGHIJK";
        for x in 0..cols as usize {
            sc.txt(ctx, &letters[x..x + 1], ox + (x as f32 + 0.5) * tile, oy - 14.0, 11.0, p.muted, Ax::C, Ay::C)?;
        }
        for y in 0..rows as usize {
            sc.txt(ctx, &(y + 1).to_string(), ox - 14.0, oy + (y as f32 + 0.5) * tile, 11.0, p.muted, Ax::C, Ay::C)?;
        }
        if st.kind == Kind::Blueprint {
            let tw = (tile * 2.9).min(tile * cols * 0.5);
            let th = tile * 0.85;
            let tx = ox + tile * cols - tw - 6.0;
            let ty = oy + tile * rows - th - 6.0;
            sc.rstroke(ctx, tx, ty, tw, th, 1.2, p.ink)?;
            sc.line(ctx, tx, ty + th / 2.0, tx + tw, ty + th / 2.0, 1.0, p.ink)?;
            sc.txt(ctx, "DEPOT-09", tx + 8.0, ty + th * 0.27, 10.0, p.ink, Ax::L, Ay::C)?;
            sc.txt(ctx, "SCALE 1:50 - SHEET 9/10", tx + 8.0, ty + th * 0.74, 8.0, p.ink, Ax::L, Ay::C)?;
        }
    }
    Ok(())
}

fn wall(ctx: &mut Context, sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) -> GameResult {
    match k {
        Kind::Blueprint => {
            sc.rstroke(ctx, px + 2.0, py + 2.0, t - 4.0, t - 4.0, 2.0 * sw, p.wall)?;
            sc.rstroke(ctx, px + 6.0, py + 6.0, t - 12.0, t - 12.0, 1.0, p.hatch)?;
            sc.line(ctx, px + 2.0, py + 2.0, px + t - 2.0, py + t - 2.0, 1.0, p.hatch)?;
            sc.line(ctx, px + t - 2.0, py + 2.0, px + 2.0, py + t - 2.0, 1.0, p.hatch)?;
        }
        Kind::Neon => {
            sc.rrfill(ctx, px + 1.5, py + 1.5, t - 3.0, t - 3.0, 5.0, p.wall)?;
            sc.line(ctx, px + 5.0, py + 3.0, px + t - 5.0, py + 3.0, 1.6 * sw, p.goal)?;
        }
        Kind::Loft => {
            sc.rrfill(ctx, px + 1.0, py + 1.0, t - 2.0, t - 2.0, 6.0, p.wall)?;
            sc.rrstroke(ctx, px + 1.0, py + 1.0, t - 2.0, t - 2.0, 6.0, 1.5, p.hatch)?;
            sc.line(ctx, px + 4.0, py + 4.0, px + t - 4.0, py + 4.0, 2.0, rgb(0.88, 0.75, 0.56))?;
            sc.line(ctx, px + 4.0, py + t * 0.5, px + t - 4.0, py + t * 0.5, 1.0, p.hatch)?;
        }
    }
    Ok(())
}

fn goal(ctx: &mut Context, sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32, time: f32) -> GameResult {
    let cx = px + t / 2.0; let cy = py + t / 2.0;
    let pulse = 0.55 + 0.35 * (time * 2.6 + px * 0.01 + py * 0.01).sin();
    match k {
        Kind::Blueprint => {
            sc.dash_circle(ctx, cx, cy, t * 0.3, 1.6 * sw, alpha(p.goal, pulse), time * 0.8)?;
            sc.line(ctx, cx - t * 0.42, cy, cx - t * 0.3, cy, 1.4 * sw, p.goal)?;
            sc.line(ctx, cx + t * 0.3, cy, cx + t * 0.42, cy, 1.4 * sw, p.goal)?;
            sc.line(ctx, cx, cy - t * 0.42, cx, cy - t * 0.3, 1.4 * sw, p.goal)?;
            sc.line(ctx, cx, cy + t * 0.3, cx, cy + t * 0.42, 1.4 * sw, p.goal)?;
            sc.cfill(ctx, cx, cy, 2.0, p.goal)?;
        }
        Kind::Neon => {
            let d = t * 0.3;
            sc.poly(ctx, &[(cx, cy - d), (cx + d, cy), (cx, cy + d), (cx - d, cy)], alpha(p.goal, 0.18))?;
            sc.line(ctx, cx, cy - d, cx + d, cy, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.line(ctx, cx + d, cy, cx, cy + d, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.line(ctx, cx, cy + d, cx - d, cy, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.line(ctx, cx - d, cy, cx, cy - d, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.cfill(ctx, cx, cy, 2.2, p.goal)?;
        }
        Kind::Loft => {
            sc.dash_rect(ctx, px + t * 0.22, py + t * 0.22, t * 0.56, t * 0.56, 2.0 * sw, alpha(p.goal, pulse), 5.0)?;
            sc.cfill(ctx, cx, cy, 2.4, p.goal)?;
        }
    }
    Ok(())
}

fn crate_(ctx: &mut Context, sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, ghost: bool, sw: f32) -> GameResult {
    let i = t * 0.1;
    let (x, y, w, h) = (px + i, py + i, t - 2.0 * i, t - 2.0 * i);
    if ghost { sc.dash_rect(ctx, x, y, w, h, 2.0 * sw, p.crate_, 5.0)?; return Ok(()); }
    match k {
        Kind::Blueprint => {
            sc.rstroke(ctx, x, y, w, h, 2.4 * sw, p.crate_)?;
            sc.line(ctx, x, y, x + w, y + h, 1.4 * sw, p.crate_)?;
            sc.line(ctx, x + w, y, x, y + h, 1.4 * sw, p.crate_)?;
        }
        Kind::Neon => {
            sc.rrfill(ctx, x, y, w, h, 6.0, p.crate_)?;
            sc.rrstroke(ctx, x, y, w, h, 6.0, 2.0, rgb(0.54, 0.35, 0.0))?;
            sc.rfill(ctx, x + 3.0, py + t / 2.0 - t * 0.06, w - 6.0, t * 0.12, rgba(0.0, 0.0, 0.0, 0.18))?;
        }
        Kind::Loft => {
            sc.rrfill(ctx, x, y, w, h, 5.0, p.crate_)?;
            sc.rrstroke(ctx, x, y, w, h, 5.0, 1.6, rgb(0.54, 0.35, 0.16))?;
            sc.line(ctx, px + t * 0.36, y, px + t * 0.36, y + h, 1.0, alpha(p.hatch, 0.6))?;
            sc.line(ctx, px + t * 0.64, y, px + t * 0.64, y + h, 1.0, alpha(p.hatch, 0.6))?;
            sc.line(ctx, x, y + h, x + w, y, t * 0.08, rgb(0.78, 0.37, 0.24))?;
        }
    }
    Ok(())
}

fn player(ctx: &mut Context, sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, ghost: bool, sw: f32, time: f32) -> GameResult {
    let cx = px + t / 2.0;
    let cy = py + t / 2.0 + (time * 2.2).sin() * t * 0.02;
    let r = t * 0.3;
    match k {
        Kind::Blueprint => {
            if ghost { sc.dash_circle(ctx, cx, cy, r, 2.0 * sw, p.player, 0.0)?; return Ok(()); }
            sc.cfill(ctx, cx, cy, r, alpha(p.player, 0.12))?;
            sc.cstroke(ctx, cx, cy, r, 2.4 * sw, p.player)?;
            sc.poly(ctx, &[(cx, cy - r - 4.0), (cx - r * 0.4, cy - r * 0.2), (cx + r * 0.4, cy - r * 0.2)], p.player)?;
            sc.cfill(ctx, cx, cy, 2.4, p.player)?;
            sc.dash_circle(ctx, cx, cy, r * 1.3, 1.2, alpha(p.player, 0.5), time * 0.6)?;
        }
        Kind::Neon => {
            if ghost { sc.dash_rect(ctx, cx - r, cy - r, r * 2.0, r * 2.0, 2.0 * sw, p.player, 5.0)?; return Ok(()); }
            sc.rrfill(ctx, cx - r, cy - r, r * 2.0, r * 2.0, r * 0.4, p.player)?;
            sc.rrfill(ctx, cx - r * 0.5, cy - r * 0.7, r, r * 0.5, 3.0, p.goal)?;
            sc.cfill(ctx, cx, cy - r - 4.0, 2.4, rgb(1.0, 0.18, 0.58))?;
        }
        Kind::Loft => {
            if ghost { sc.dash_circle(ctx, cx, cy, r, 2.0 * sw, p.player, 0.0)?; return Ok(()); }
            sc.cfill(ctx, cx, cy, r, p.player)?;
            sc.cfill(ctx, cx, cy - r * 0.5, r * 0.55, rgb(0.56, 0.25, 0.14))?;
            sc.cfill(ctx, cx, cy - r * 0.2, r * 0.18, rgb(0.96, 0.92, 0.82))?;
        }
    }
    Ok(())
}

/* ---------- UI ---------- */
fn ui_button(
    ctx: &mut Context, sc: &mut Scene, buttons: &mut Vec<(Rect, Action)>,
    x: f32, y: f32, w: f32, h: f32, label: &str, action: Action, active: bool, p: Pal, mouse: (f32, f32),
) -> GameResult {
    let r = Rect::new(x, y, w, h);
    let hover = in_rect(r, mouse.0, mouse.1);
    let bg = if active { p.accent } else { p.inset };
    let fg = if active { p.on_accent } else { p.text };
    let bc = if hover { p.accent } else { p.border };
    sc.rrfill(ctx, x, y, w, h, 8.0, bg)?;
    sc.rrstroke(ctx, x, y, w, h, 8.0, 1.0, bc)?;
    sc.txt(ctx, label, x + w / 2.0, y + h / 2.0, 12.0, fg, Ax::C, Ay::C)?;
    buttons.push((r, action));
    Ok(())
}

fn ui_slider(
    ctx: &mut Context, sc: &mut Scene, sliders: &mut Vec<(Rect, SliderId)>,
    x: f32, y: f32, w: f32, id: SliderId, val: f32, min: f32, max: f32, label: &str, p: Pal,
) -> GameResult {
    sc.txt(ctx, label, x, y, 11.0, p.muted, Ax::L, Ay::T)?;
    sc.txt(ctx, &format!("{:.2}", val), x + w, y, 11.0, p.text, Ax::R, Ay::T)?;
    let ty = y + 18.0; let th = 8.0;
    let t = (val - min) / (max - min);
    sc.rrfill(ctx, x, ty, w, th, 4.0, p.inset)?;
    sc.rrfill(ctx, x, ty, (w * t).max(2.0), th, 4.0, p.accent)?;
    let kx = x + w * t;
    sc.cfill(ctx, kx, ty + th / 2.0, 7.0, p.accent)?;
    sc.cstroke(ctx, kx, ty + th / 2.0, 7.0, 1.5, p.surface)?;
    sliders.push((Rect::new(x, ty - 7.0, w, th + 14.0), id));
    Ok(())
}

fn card(ctx: &mut Context, sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, title: &str, p: Pal) -> GameResult {
    sc.rrfill(ctx, x, y, w, h, 10.0, p.surface)?;
    sc.rrstroke(ctx, x, y, w, h, 10.0, 1.0, p.border)?;
    sc.txt(ctx, title, x + 14.0, y + 12.0, 10.0, p.muted, Ax::L, Ay::T)?;
    Ok(())
}

fn stat(ctx: &mut Context, sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, val: &str, lab: &str, acc: bool, p: Pal) -> GameResult {
    sc.rrfill(ctx, x, y, w, h, 8.0, p.inset)?;
    sc.rrstroke(ctx, x, y, w, h, 8.0, 1.0, p.border)?;
    sc.txt(ctx, val, x + 12.0, y + 10.0, 22.0, if acc { p.accent } else { p.text }, Ax::L, Ay::T)?;
    sc.txt(ctx, lab, x + 12.0, y + h - 18.0, 9.0, p.muted, Ax::L, Ay::T)?;
    Ok(())
}

/* ---------- EventHandler ---------- */
impl EventHandler for State {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32().min(0.05);
        self.time += dt;
        self.kick *= (-dt * 5.0).exp();
        for (i, m) in self.motes.iter_mut().enumerate() {
            m.y -= m.v * dt;
            if m.y < -0.02 { m.y = 1.02; m.x = hash(i as f32 + self.time); }
        }
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let (w, h) = ctx.gfx.drawable_size();
        let p = pal(self.kind);
        let mouse = self.mouse;
        let mut sc = Scene::default();
        let mut buttons = Vec::new();
        let mut sliders = Vec::new();

        sc.rfill(ctx, 0.0, 0.0, w, h, p.paper)?;

        sc.txt(ctx, "SOKOBAN - LAB", 24.0, 16.0, 22.0, p.ink, Ax::L, Ay::T)?;
        sc.txt(ctx, "ggez prototype - level rendering - three themes", 24.0, 42.0, 11.0, p.muted, Ax::L, Ay::T)?;
        let tw = 110.0;
        let tx = w - 24.0 - tw * 3.0 - 12.0;
        ui_button(ctx, &mut sc, &mut buttons, tx, 16.0, tw, 32.0, "BLUEPRINT", Action::Theme(Kind::Blueprint), self.kind == Kind::Blueprint, p, mouse)?;
        ui_button(ctx, &mut sc, &mut buttons, tx + tw + 6.0, 16.0, tw, 32.0, "NEON", Action::Theme(Kind::Neon), self.kind == Kind::Neon, p, mouse)?;
        ui_button(ctx, &mut sc, &mut buttons, tx + (tw + 6.0) * 2.0, 16.0, tw, 32.0, "LOFT", Action::Theme(Kind::Loft), self.kind == Kind::Loft, p, mouse)?;

        let panel_w = 320.0; let margin = 16.0;
        let panel_x = w - panel_w - margin;
        let body_y = 76.0; let body_h = h - 60.0 - 40.0 - margin;
        let board_w = panel_x - margin * 2.0;

        sc.rrfill(ctx, margin, body_y, board_w, body_h, 12.0, p.surface)?;
        sc.rrstroke(ctx, margin, body_y, board_w, body_h, 12.0, 1.0, p.border)?;
        draw_board(ctx, &mut sc, self, p, margin, body_y, board_w, body_h)?;

        let cx = panel_x + 14.0; let cw = panel_w - 28.0;
        let mut y = body_y;
        card(ctx, &mut sc, panel_x, y, panel_w, 78.0, "LEVEL", p)?;
        sc.txt(ctx, "09 - GATE", cx, y + 32.0, 18.0, p.ink, Ax::L, Ay::T)?;
        sc.txt(ctx, "PAR 28 - DIFFICULTY ***", cx, y + 56.0, 11.0, p.muted, Ax::L, Ay::T)?;
        y += 90.0;

        card(ctx, &mut sc, panel_x, y, panel_w, 118.0, "STATS", p)?;
        let sw2 = (cw - 8.0) / 2.0;
        stat(ctx, &mut sc, cx, y + 30.0, sw2, 38.0, "24", "MOVES", true, p)?;
        stat(ctx, &mut sc, cx + sw2 + 8.0, y + 30.0, sw2, 38.0, "9", "PUSHES", false, p)?;
        stat(ctx, &mut sc, cx, y + 72.0, sw2, 38.0, "1:47", "TIME", false, p)?;
        stat(ctx, &mut sc, cx + sw2 + 8.0, y + 72.0, sw2, 38.0, "28", "BEST", true, p)?;
        y += 130.0;

        card(ctx, &mut sc, panel_x, y, panel_w, 210.0, "DISPLAY", p)?;
        ui_slider(ctx, &mut sc, &mut sliders, cx, y + 32.0, cw, SliderId::Scale, self.scale, 0.6, 1.4, "SCALE", p)?;
        ui_slider(ctx, &mut sc, &mut sliders, cx, y + 74.0, cw, SliderId::Stroke, self.stroke_w, 0.6, 2.0, "LINE WIDTH", p)?;
        let bw3 = (cw - 12.0) / 3.0;
        ui_button(ctx, &mut sc, &mut buttons, cx, y + 116.0, bw3, 30.0, "GRID", Action::Grid, self.grid, p, mouse)?;
        ui_button(ctx, &mut sc, &mut buttons, cx + bw3 + 6.0, y + 116.0, bw3, 30.0, "LABELS", Action::Labels, self.labels, p, mouse)?;
        ui_button(ctx, &mut sc, &mut buttons, cx + (bw3 + 6.0) * 2.0, y + 116.0, bw3, 30.0, "WIRE", Action::Ghost, self.ghost, p, mouse)?;
        ui_button(ctx, &mut sc, &mut buttons, cx, y + 154.0, cw, 32.0, "RESET VIEW", Action::Reset, false, p, mouse)?;
        y += 222.0;

        card(ctx, &mut sc, panel_x, y, panel_w, 92.0, "ABOUT", p)?;
        sc.txt(ctx, "Visual prototype only.", cx, y + 32.0, 12.0, p.text, Ax::L, Ay::T)?;
        sc.txt(ctx, "No game logic wired.", cx, y + 50.0, 12.0, p.muted, Ax::L, Ay::T)?;
        sc.txt(ctx, "Drag sliders - click toggles.", cx, y + 68.0, 12.0, p.muted, Ax::L, Ay::T)?;
        y += 104.0;

        card(ctx, &mut sc, panel_x, y, panel_w, 84.0, "CAMPAIGN", p)?;
        sc.txt(ctx, "OPEN 9/10 - STARS 21/30", cx, y + 32.0, 12.0, p.text, Ax::L, Ay::T)?;
        sc.rrfill(ctx, cx, y + 56.0, cw, 8.0, 4.0, p.inset)?;
        sc.rrfill(ctx, cx, y + 56.0, cw * 0.9, 8.0, 4.0, p.accent)?;

        sc.txt(ctx, "ggez 0.9 - procedural meshes - appearance only, no game logic", 24.0, h - 26.0, 11.0, p.muted, Ax::L, Ay::C)?;

        self.buttons = buttons;
        self.sliders = sliders;

        let mut canvas = Canvas::from_frame(ctx, p.paper);
        for (m, dp) in &sc.meshes { let _ = canvas.draw(m, dp.clone()); }
        for (t, dp) in &sc.texts { let _ = canvas.draw(t, dp.clone()); }
        canvas.finish(ctx)
    }

    fn mouse_button_down_event(&mut self, _ctx: &mut Context, button: MouseButton, x: f32, y: f32) -> GameResult {
        if button != MouseButton::Left { return Ok(()); }
        self.mouse = (x, y);
        for (r, id) in &self.sliders {
            if in_rect(*r, x, y) { let id = *id; let r = *r; self.dragging = Some(id); self.set_slider(id, x, r); self.kick = 1.0; return Ok(()); }
        }
        for (r, a) in &self.buttons {
            if in_rect(*r, x, y) { self.apply(*a); return Ok(()); }
        }
        Ok(())
    }

    fn mouse_button_up_event(&mut self, _ctx: &mut Context, _button: MouseButton, _x: f32, _y: f32) -> GameResult {
        self.dragging = None; Ok(())
    }

    fn mouse_motion_event(&mut self, _ctx: &mut Context, x: f32, y: f32, _dx: f32, _dy: f32) -> GameResult {
        self.mouse = (x, y);
        if let Some(id) = self.dragging {
            if let Some((r, _)) = self.sliders.iter().find(|(_, sid)| *sid == id) {
                let r = *r; self.set_slider(id, x, r);
            }
        }
        Ok(())
    }
}

fn main() -> GameResult {
    let (ctx, event_loop) = ContextBuilder::new("sokoban_lab", "prototype")
        .window_setup(conf::WindowSetup::default().title("SOKOBAN LAB - ggez prototype"))
        .window_mode(conf::WindowMode::default().dimensions(1180.0, 780.0))
        .build()?;
    event::run(ctx, event_loop, State::new())
}
