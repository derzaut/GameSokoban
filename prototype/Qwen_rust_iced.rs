use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::theme::Palette;
use iced::widget::button::Status;
use iced::widget::canvas::{
    fill, stroke, Canvas, Fill, Frame, Geometry, LineDash, Path, Program, Stroke, Text as CanvasText,
};
use iced::widget::{button, column, container, row, scrollable, slider, text};
use iced::{
    Alignment, Border, Color, Element, Font, Length, Pixels, Point, Rectangle, Renderer, Shadow,
    Size, Theme,
};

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind { Blueprint, Neon, Loft }

#[derive(Clone, Copy)]
struct Pal {
    paper: Color, ink: Color, faint: Color, grid: Color, wall: Color, hatch: Color,
    goal: Color, crate_: Color, player: Color, accent: Color, on_accent: Color,
    surface: Color, inset: Color, border: Color, text: Color, muted: Color,
    good: Color,
}

fn pal(k: Kind) -> Pal {
    match k {
        Kind::Blueprint => Pal {
            paper: Color::from_rgb(0.071, 0.235, 0.494),
            ink: Color::from_rgb(0.88, 0.94, 1.0),
            faint: Color::from_rgba(0.86, 0.93, 1.0, 0.07),
            grid: Color::from_rgba(0.86, 0.93, 1.0, 0.13),
            wall: Color::from_rgba(0.90, 0.95, 1.0, 0.92),
            hatch: Color::from_rgba(0.86, 0.93, 1.0, 0.32),
            goal: Color::from_rgb(0.62, 0.85, 1.0),
            crate_: Color::from_rgb(1.0, 0.79, 0.30),
            player: Color::from_rgb(0.95, 0.97, 1.0),
            accent: Color::from_rgb(0.62, 0.85, 1.0),
            on_accent: Color::from_rgb(0.03, 0.15, 0.31),
            surface: Color::from_rgb(0.050, 0.170, 0.380),
            inset: Color::from_rgb(0.040, 0.140, 0.330),
            border: Color::from_rgba(0.75, 0.86, 1.0, 0.30),
            text: Color::from_rgb(0.92, 0.95, 1.0),
            muted: Color::from_rgb(0.62, 0.73, 0.91),
            good: Color::from_rgb(0.49, 1.0, 0.69),
        },
        Kind::Neon => Pal {
            paper: Color::from_rgb(0.043, 0.055, 0.10),
            ink: Color::from_rgb(0.91, 0.93, 1.0),
            faint: Color::from_rgba(0.50, 0.60, 1.0, 0.06),
            grid: Color::from_rgba(0.50, 0.60, 1.0, 0.10),
            wall: Color::from_rgb(0.17, 0.22, 0.40),
            hatch: Color::from_rgba(0.13, 0.83, 0.93, 0.50),
            goal: Color::from_rgb(0.13, 0.83, 0.93),
            crate_: Color::from_rgb(1.0, 0.69, 0.13),
            player: Color::from_rgb(0.90, 0.92, 1.0),
            accent: Color::from_rgb(0.13, 0.83, 0.93),
            on_accent: Color::from_rgb(0.02, 0.07, 0.10),
            surface: Color::from_rgb(0.067, 0.090, 0.180),
            inset: Color::from_rgb(0.050, 0.070, 0.140),
            border: Color::from_rgb(0.16, 0.21, 0.38),
            text: Color::from_rgb(0.91, 0.93, 1.0),
            muted: Color::from_rgb(0.55, 0.58, 0.72),
            good: Color::from_rgb(0.64, 0.90, 0.21),
        },
        Kind::Loft => Pal {
            paper: Color::from_rgb(0.937, 0.890, 0.796),
            ink: Color::from_rgb(0.23, 0.17, 0.12),
            faint: Color::from_rgba(0.55, 0.42, 0.25, 0.10),
            grid: Color::from_rgba(0.55, 0.42, 0.25, 0.18),
            wall: Color::from_rgb(0.63, 0.49, 0.28),
            hatch: Color::from_rgba(0.54, 0.42, 0.24, 0.50),
            goal: Color::from_rgb(0.49, 0.61, 0.42),
            crate_: Color::from_rgb(0.78, 0.54, 0.27),
            player: Color::from_rgb(0.78, 0.37, 0.24),
            accent: Color::from_rgb(0.78, 0.37, 0.24),
            on_accent: Color::from_rgb(0.98, 0.95, 0.89),
            surface: Color::from_rgb(0.980, 0.953, 0.890),
            inset: Color::from_rgb(0.960, 0.920, 0.840),
            border: Color::from_rgb(0.85, 0.77, 0.61),
            text: Color::from_rgb(0.23, 0.17, 0.12),
            muted: Color::from_rgb(0.54, 0.45, 0.33),
            good: Color::from_rgb(0.37, 0.56, 0.31),
        },
    }
}

/* ---------- состояние / сообщения (только вид) ---------- */
struct State {
    kind: Kind, grid: bool, annotations: bool, ghost: bool, scale: f32, stroke_w: f32,
}
impl Default for State {
    fn default() -> Self {
        Self { kind: Kind::Blueprint, grid: true, annotations: true, ghost: false, scale: 1.0, stroke_w: 1.0 }
    }
}
impl State {
    fn iced_theme(&self) -> Theme {
        let p = pal(self.kind);
        Theme::custom(
            "sokoban".to_string(),
            Palette {
                background: p.paper, text: p.text, primary: p.accent,
                success: p.good, danger: Color::from_rgb(0.91, 0.30, 0.34),
            },
        )
    }
}

#[derive(Debug, Clone)]
enum Message {
    SetTheme(Kind), ToggleGrid, ToggleAnnotations, ToggleGhost, SetScale(f32), SetStroke(f32),
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::SetTheme(k) => state.kind = k,
        Message::ToggleGrid => state.grid = !state.grid,
        Message::ToggleAnnotations => state.annotations = !state.annotations,
        Message::ToggleGhost => state.ghost = !state.ghost,
        Message::SetScale(v) => state.scale = v,
        Message::SetStroke(v) => state.stroke_w = v,
    }
}

/* ---------- canvas ---------- */
struct Board {
    pal: Pal, kind: Kind, level: &'static [&'static str],
    grid: bool, annotations: bool, ghost: bool, scale: f32, stroke_w: f32,
}

impl Program<Message> for Board {
    type State = ();
    fn draw(
        &self, _: &(), renderer: &Renderer, _: &Theme, bounds: Rectangle, _: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut f = Frame::new(renderer, bounds.size());
        let p = self.pal;
        f.fill(&rect(0.0, 0.0, bounds.width, bounds.height), fill(p.paper));

        let cols = self.level[0].len() as f32;
        let rows = self.level.len() as f32;
        let pad = if self.annotations { 36.0 } else { 22.0 };
        let tile = (((bounds.width - pad * 2.0) / cols)
            .min((bounds.height - pad * 2.0) / rows))
            .min(80.0)
            * self.scale;
        let bw = tile * cols;
        let bh = tile * rows;
        let ox = (bounds.width - bw) / 2.0;
        let oy = (bounds.height - bh) / 2.0;
        let sw = self.stroke_w;

        draw_floor(&mut f, self.kind, p, ox, oy, bw, bh, tile, cols, rows, self.grid, sw);

        for (y, line) in self.level.iter().enumerate() {
            for (x, ch) in line.chars().enumerate() {
                let px = ox + x as f32 * tile;
                let py = oy + y as f32 * tile;
                match ch {
                    '#' => draw_wall(&mut f, self.kind, p, px, py, tile, sw),
                    '.' => draw_goal(&mut f, self.kind, p, px, py, tile, sw),
                    '$' => draw_crate(&mut f, self.kind, p, px, py, tile, self.ghost, sw),
                    '@' => draw_player(&mut f, self.kind, p, px, py, tile, self.ghost, sw),
                    _ => {}
                }
            }
        }

        if self.annotations {
            draw_annotations(&mut f, self.kind, p, ox, oy, bw, bh, tile, cols, rows);
        }
        vec![f.into_geometry()]
    }
}

/* ---------- примитивы ---------- */
fn fill(c: Color) -> Fill {
    Fill { style: fill::Style::Solid(c), ..Fill::default() }
}
fn solid(c: Color, w: f32) -> Stroke<'static> {
    Stroke::default().with_color(c).with_width(w)
}
fn dashed(c: Color, w: f32, seg: &'static [f32]) -> Stroke<'static> {
    Stroke {
        style: stroke::Style::Solid(c), width: w,
        line_dash: LineDash { segments: seg, offset: 0 },
        ..Stroke::default()
    }
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Path {
    Path::rectangle(Point::new(x, y), Size::new(w, h))
}
fn alpha(c: Color, a: f32) -> Color { Color::from_rgba(c.r, c.g, c.b, a) }
fn label(f: &mut Frame, s: &str, x: f32, y: f32, size: f32, color: Color, center: bool) {
    f.fill_text(CanvasText {
        content: s.to_string(),
        position: Point::new(x, y),
        color,
        size: Pixels(size),
        font: Font::MONOSPACE,
        horizontal_alignment: if center { Horizontal::Center } else { Horizontal::Left },
        vertical_alignment: Vertical::Center,
        ..Default::default()
    });
}

/* ---------- элементы поля ---------- */
fn draw_floor(
    f: &mut Frame, k: Kind, p: Pal, ox: f32, oy: f32, bw: f32, bh: f32,
    tile: f32, cols: f32, rows: f32, grid: bool, sw: f32,
) {
    match k {
        Kind::Blueprint => {
            if grid {
                let minor = Path::new(|b| {
                    for i in 0..=(cols as usize * 2) {
                        let x = ox + i as f32 * tile / 2.0;
                        b.move_to(Point::new(x, oy)); b.line_to(Point::new(x, oy + bh));
                    }
                    for i in 0..=(rows as usize * 2) {
                        let y = oy + i as f32 * tile / 2.0;
                        b.move_to(Point::new(ox, y)); b.line_to(Point::new(ox + bw, y));
                    }
                });
                f.stroke(&minor, solid(p.faint, 1.0));
                let major = Path::new(|b| {
                    for i in 0..=cols as usize {
                        let x = ox + i as f32 * tile;
                        b.move_to(Point::new(x, oy)); b.line_to(Point::new(x, oy + bh));
                    }
                    for i in 0..=rows as usize {
                        let y = oy + i as f32 * tile;
                        b.move_to(Point::new(ox, y)); b.line_to(Point::new(ox + bw, y));
                    }
                });
                f.stroke(&major, solid(p.grid, 1.0));
            }
            f.stroke(&rect(ox, oy, bw, bh), solid(p.ink, 2.0 * sw));
            f.stroke(&rect(ox - 5.0, oy - 5.0, bw + 10.0, bh + 10.0), solid(p.border, 1.0));
        }
        Kind::Neon => {
            f.fill(&rect(ox - 8.0, oy - 8.0, bw + 16.0, bh + 16.0), fill(p.surface));
            f.stroke(&rect(ox - 8.0, oy - 8.0, bw + 16.0, bh + 16.0), solid(p.border, 1.5));
            if grid {
                let g = Path::new(|b| {
                    for i in 0..=cols as usize {
                        let x = ox + i as f32 * tile;
                        b.move_to(Point::new(x, oy)); b.line_to(Point::new(x, oy + bh));
                    }
                    for i in 0..=rows as usize {
                        let y = oy + i as f32 * tile;
                        b.move_to(Point::new(ox, y)); b.line_to(Point::new(ox + bw, y));
                    }
                });
                f.stroke(&g, solid(p.faint, 1.0));
            }
        }
        Kind::Loft => {
            f.fill(&rect(ox - 8.0, oy - 8.0, bw + 16.0, bh + 16.0), fill(p.surface));
            for y in 0..rows as usize {
                let c = if y % 2 == 0 { p.paper }
                    else { Color::from_rgb(p.paper.r * 0.96, p.paper.g * 0.95, p.paper.b * 0.93) };
                f.fill(&rect(ox, oy + y as f32 * tile, bw, tile), fill(c));
                f.stroke(
                    &Path::line(Point::new(ox, oy + y as f32 * tile), Point::new(ox + bw, oy + y as f32 * tile)),
                    solid(p.grid, 1.0),
                );
            }
            f.stroke(&rect(ox - 8.0, oy - 8.0, bw + 16.0, bh + 16.0), solid(p.border, 1.5));
        }
    }
}

fn draw_wall(f: &mut Frame, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) {
    match k {
        Kind::Blueprint => {
            f.stroke(&rect(px + 2.0, py + 2.0, t - 4.0, t - 4.0), solid(p.wall, 2.0 * sw));
            f.stroke(&rect(px + 6.0, py + 6.0, t - 12.0, t - 12.0), solid(p.hatch, 1.0));
            let x = Path::new(|b| {
                b.move_to(Point::new(px + 2.0, py + 2.0)); b.line_to(Point::new(px + t - 2.0, py + t - 2.0));
                b.move_to(Point::new(px + t - 2.0, py + 2.0)); b.line_to(Point::new(px + 2.0, py + t - 2.0));
            });
            f.stroke(&x, solid(p.hatch, 1.0));
        }
        Kind::Neon => {
            f.fill(&rect(px + 1.5, py + 1.5, t - 3.0, t - 3.0), fill(p.wall));
            f.stroke(&Path::line(Point::new(px + 5.0, py + 3.0), Point::new(px + t - 5.0, py + 3.0)), solid(p.goal, 1.6 * sw));
        }
        Kind::Loft => {
            f.fill(&rect(px + 1.0, py + 1.0, t - 2.0, t - 2.0), fill(p.wall));
            f.stroke(&rect(px + 1.0, py + 1.0, t - 2.0, t - 2.0), solid(p.hatch, 1.5));
            f.stroke(&Path::line(Point::new(px + 4.0, py + 4.0), Point::new(px + t - 4.0, py + 4.0)), solid(Color::from_rgb(0.88, 0.75, 0.56), 2.0));
            f.stroke(&Path::line(Point::new(px + 4.0, py + t * 0.5), Point::new(px + t - 4.0, py + t * 0.5)), solid(p.hatch, 1.0));
        }
    }
}

fn draw_goal(f: &mut Frame, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) {
    let cx = px + t / 2.0;
    let cy = py + t / 2.0;
    match k {
        Kind::Blueprint => {
            f.stroke(&Path::circle(Point::new(cx, cy), t * 0.3), dashed(p.goal, 1.6 * sw, &[6.0, 5.0]));
            let ch = Path::new(|b| {
                b.move_to(Point::new(cx - t * 0.42, cy)); b.line_to(Point::new(cx - t * 0.3, cy));
                b.move_to(Point::new(cx + t * 0.3, cy)); b.line_to(Point::new(cx + t * 0.42, cy));
                b.move_to(Point::new(cx, cy - t * 0.42)); b.line_to(Point::new(cx, cy - t * 0.3));
                b.move_to(Point::new(cx, cy + t * 0.3)); b.line_to(Point::new(cx, cy + t * 0.42));
            });
            f.stroke(&ch, solid(p.goal, 1.4 * sw));
            f.fill(&Path::circle(Point::new(cx, cy), 2.0), fill(p.goal));
        }
        Kind::Neon => {
            let d = t * 0.3;
            let diamond = Path::new(|b| {
                b.move_to(Point::new(cx, cy - d)); b.line_to(Point::new(cx + d, cy));
                b.line_to(Point::new(cx, cy + d)); b.line_to(Point::new(cx - d, cy)); b.close();
            });
            f.stroke(&diamond, solid(alpha(p.goal, 0.25), 5.0));
            f.stroke(&diamond, solid(p.goal, 2.0 * sw));
            f.fill(&Path::circle(Point::new(cx, cy), 2.2), fill(p.goal));
        }
        Kind::Loft => {
            f.stroke(&rect(px + t * 0.22, py + t * 0.22, t * 0.56, t * 0.56), dashed(p.goal, 2.0 * sw, &[5.0, 4.0]));
            f.fill(&Path::circle(Point::new(cx, cy), 2.4), fill(p.goal));
        }
    }
}

fn draw_crate(f: &mut Frame, k: Kind, p: Pal, px: f32, py: f32, t: f32, ghost: bool, sw: f32) {
    let i = t * 0.1;
    let r = rect(px + i, py + i, t - 2.0 * i, t - 2.0 * i);
    if ghost {
        f.stroke(&r, dashed(p.crate_, 2.0 * sw, &[5.0, 4.0]));
        return;
    }
    match k {
        Kind::Blueprint => {
            f.stroke(&r, solid(p.crate_, 2.4 * sw));
            let x = Path::new(|b| {
                b.move_to(Point::new(px + i, py + i)); b.line_to(Point::new(px + t - i, py + t - i));
                b.move_to(Point::new(px + t - i, py + i)); b.line_to(Point::new(px + i, py + t - i));
            });
            f.stroke(&x, solid(p.crate_, 1.4 * sw));
        }
        Kind::Neon => {
            f.fill(&r, fill(p.crate_));
            f.stroke(&r, solid(Color::from_rgb(0.54, 0.35, 0.0), 2.0));
            f.fill(&rect(px + i + 3.0, py + t / 2.0 - t * 0.06, t - 2.0 * i - 6.0, t * 0.12), fill(Color::from_rgba(0.0, 0.0, 0.0, 0.18)));
        }
        Kind::Loft => {
            f.fill(&r, fill(p.crate_));
            f.stroke(&r, solid(Color::from_rgb(0.54, 0.35, 0.16), 1.6));
            f.stroke(&Path::line(Point::new(px + t * 0.36, py + i), Point::new(px + t * 0.36, py + t - i)), solid(alpha(p.hatch, 0.6), 1.0));
            f.stroke(&Path::line(Point::new(px + t * 0.64, py + i), Point::new(px + t * 0.64, py + t - i)), solid(alpha(p.hatch, 0.6), 1.0));
            f.stroke(&Path::line(Point::new(px + i, py + t - i), Point::new(px + t - i, py + i)), solid(Color::from_rgb(0.78, 0.37, 0.24), t * 0.08));
        }
    }
}

fn draw_player(f: &mut Frame, k: Kind, p: Pal, px: f32, py: f32, t: f32, ghost: bool, sw: f32) {
    let cx = px + t / 2.0;
    let cy = py + t / 2.0;
    let r = t * 0.3;
    match k {
        Kind::Blueprint => {
            f.fill(&Path::circle(Point::new(cx, cy), r), fill(alpha(p.player, 0.12)));
            f.stroke(&Path::circle(Point::new(cx, cy), r), solid(p.player, 2.4 * sw));
            let w = Path::new(|b| {
                b.move_to(Point::new(cx, cy - r - 4.0));
                b.line_to(Point::new(cx - r * 0.4, cy - r * 0.2));
                b.line_to(Point::new(cx + r * 0.4, cy - r * 0.2));
                b.close();
            });
            f.fill(&w, fill(p.player));
            f.fill(&Path::circle(Point::new(cx, cy), 2.4), fill(p.player));
            f.stroke(&Path::circle(Point::new(cx, cy), r * 1.3), dashed(p.player, 1.2, &[4.0, 5.0]));
        }
        Kind::Neon => {
            let body = rect(cx - r, cy - r, r * 2.0, r * 2.0);
            if ghost { f.stroke(&body, dashed(p.player, 2.0 * sw, &[5.0, 4.0])); return; }
            f.fill(&body, fill(p.player));
            f.fill(&rect(cx - r * 0.5, cy - r * 0.7, r, r * 0.5), fill(p.goal));
            f.fill(&Path::circle(Point::new(cx, cy - r - 4.0), 2.4), fill(Color::from_rgb(1.0, 0.18, 0.58)));
        }
        Kind::Loft => {
            if ghost { f.stroke(&Path::circle(Point::new(cx, cy), r), dashed(p.player, 2.0 * sw, &[5.0, 4.0])); return; }
            f.fill(&Path::circle(Point::new(cx, cy), r), fill(p.player));
            f.fill(&Path::circle(Point::new(cx, cy - r * 0.5), r * 0.55), fill(Color::from_rgb(0.56, 0.25, 0.14)));
            f.fill(&Path::circle(Point::new(cx, cy - r * 0.2), r * 0.18), fill(Color::from_rgb(0.96, 0.92, 0.82)));
        }
    }
}

fn draw_annotations(
    f: &mut Frame, k: Kind, p: Pal, ox: f32, oy: f32, bw: f32, bh: f32,
    tile: f32, cols: f32, rows: f32,
) {
    let letters = "ABCDEFGHIJK";
    for x in 0..cols as usize {
        label(f, &letters[x..x + 1], ox + (x as f32 + 0.5) * tile, oy - 14.0, 11.0, p.muted, true);
    }
    for y in 0..rows as usize {
        label(f, &(y + 1).to_string(), ox - 14.0, oy + (y as f32 + 0.5) * tile, 11.0, p.muted, true);
    }
    if k == Kind::Blueprint {
        let tw = (tile * 2.9).min(bw * 0.5);
        let th = tile * 0.85;
        let tx = ox + bw - tw - 6.0;
        let ty = oy + bh - th - 6.0;
        f.stroke(&rect(tx, ty, tw, th), solid(p.ink, 1.2));
        f.stroke(&Path::line(Point::new(tx, ty + th / 2.0), Point::new(tx + tw, ty + th / 2.0)), solid(p.ink, 1.0));
        label(f, "СКЛАД-09", tx + 8.0, ty + th * 0.27, 10.0, p.ink, false);
        label(f, "М 1:50 · ЛИСТ 9/10", tx + 8.0, ty + th * 0.74, 8.0, p.ink, false);
    }
}

/* ---------- UI-хелперы ---------- */
fn panel_style(p: Pal) -> container::Style {
    container::Style {
        background: Some(p.surface.into()),
        text_color: Some(p.text),
        border: Border { color: p.border, width: 1.0, radius: 10.0.into() },
        shadow: Shadow::default(),
    }
}

fn chip(p: Pal, label: &str, active: bool, msg: Message) -> Element<'static, Message> {
    button(text(label.to_string()).size(12).font(Font::MONOSPACE))
        .on_press(msg)
        .padding(8)
        .style(move |_t, status| {
            let bg = if active { p.accent } else { p.inset };
            let fg = if active { p.on_accent } else { p.text };
            let bc = if matches!(status, Status::Hovered) { p.accent } else { p.border };
            button::Style {
                background: Some(bg.into()), text_color: fg,
                border: Border { color: bc, width: 1.0, radius: 8.0.into() },
                shadow: Shadow::default(),
            }
        })
        .into()
}

fn toggle(p: Pal, label: &str, on: bool, msg: Message) -> Element<'static, Message> {
    let mark = if on { "● " } else { "○ " };
    button(text(format!("{mark}{label}")).size(12).font(Font::MONOSPACE))
        .on_press(msg)
        .padding(9)
        .width(Length::Fill)
        .style(move |_t, status| {
            let bg = if on { p.accent } else { p.inset };
            let fg = if on { p.on_accent } else { p.text };
            let bc = if matches!(status, Status::Hovered) { p.accent } else { p.border };
            button::Style {
                background: Some(bg.into()), text_color: fg,
                border: Border { color: bc, width: 1.0, radius: 8.0.into() },
                shadow: Shadow::default(),
            }
        })
        .into()
}

fn card<'a>(p: Pal, title: &str, body: Element<'a, Message>) -> Element<'a, Message> {
    container(
        column![
            text(title.to_string()).size(10).font(Font::MONOSPACE)
                .style(move |_| text::Style { color: Some(p.muted) }),
            body,
        ]
        .spacing(10),
    )
    .padding(14)
    .width(Length::Fill)
    .style(move |_| panel_style(p))
    .into()
}

fn stat(p: Pal, value: &str, label: &str, accent: bool) -> Element<'static, Message> {
    let vc = if accent { p.accent } else { p.text };
    container(
        column![
            text(value.to_string()).size(22).font(Font::MONOSPACE)
                .style(move |_| text::Style { color: Some(vc) }),
            text(label.to_string()).size(9)
                .style(move |_| text::Style { color: Some(p.muted) }),
        ]
        .spacing(2),
    )
    .padding(10)
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(p.inset.into()), text_color: Some(p.text),
        border: Border { color: p.border, width: 1.0, radius: 8.0.into() },
        shadow: Shadow::default(),
    })
    .into()
}

fn muted_txt(p: Pal, s: &str, size: u16) -> Element<'static, Message> {
    text(s.to_string()).size(size)
        .style(move |_| text::Style { color: Some(p.muted) })
        .into()
}

/* ---------- view ---------- */
fn view(state: &State) -> Element<Message> {
    let p = pal(state.kind);

    let header = row![
        column![
            text("SOKOBAN · LAB").size(20).font(Font::MONOSPACE)
                .style(move |_| text::Style { color: Some(p.ink) }),
            muted_txt(p, "прототип интерфейса · отрисовка уровня · без игровой логики", 11),
        ]
        .spacing(3),
        container(text("")).width(Length::Fill),
        row![
            chip(p, "ЧЕРТЁЖ", state.kind == Kind::Blueprint, Message::SetTheme(Kind::Blueprint)),
            chip(p, "НЕОН", state.kind == Kind::Neon, Message::SetTheme(Kind::Neon)),
            chip(p, "ЛОФТ", state.kind == Kind::Loft, Message::SetTheme(Kind::Loft)),
        ]
        .spacing(6),
    ]
    .spacing(16)
    .align_y(Alignment::Center)
    .padding(14)
    .width(Length::Fill);

    let board = Board {
        pal: p, kind: state.kind, level: LEVEL,
        grid: state.grid, annotations: state.annotations, ghost: state.ghost,
        scale: state.scale, stroke_w: state.stroke_w,
    };
    let canvas = container(Canvas::new(board).width(Length::Fill).height(Length::Fill))
        .padding(8)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(p.surface.into()), text_color: Some(p.text),
            border: Border { color: p.border, width: 1.0, radius: 12.0.into() },
            shadow: Shadow::default(),
        });

    let level_info = column![
        text("09 · Шлюз").size(18).font(Font::MONOSPACE)
            .style(move |_| text::Style { color: Some(p.ink) }),
        muted_txt(p, "Эталон: 28 ходов · сложность ●●●", 11),
    ]
    .spacing(4);

    let stats = column![
        row![stat(p, "24", "ХОДЫ", true), stat(p, "9", "ТОЛЧКИ", false)].spacing(8),
        row![stat(p, "1:47", "ВРЕМЯ", false), stat(p, "28", "РЕКОРД", true)].spacing(8),
    ]
    .spacing(8);

    let controls = column![
        muted_txt(p, "Масштаб", 11),
        slider(0.6..=1.4, state.scale, Message::SetScale).step(0.05),
        muted_txt(p, "Толщина линий", 11),
        slider(0.6..=2.0, state.stroke_w, Message::SetStroke).step(0.1),
        row![
            toggle(p, "Сетка", state.grid, Message::ToggleGrid),
            toggle(p, "Аннотации", state.annotations, Message::ToggleAnnotations),
        ]
        .spacing(6),
        toggle(p, "Каркас (wireframe)", state.ghost, Message::ToggleGhost),
    ]
    .spacing(8);

    let legend = column![
        muted_txt(p, "стрелки / WASD — ход", 12),
        muted_txt(p, "U — отмена · R — заново", 12),
        muted_txt(p, "в прототипе клавиши неактивны", 10),
    ]
    .spacing(6);

    let progress = column![
        text("Открыто 9/10 · ★ 21/30").size(12).font(Font::MONOSPACE)
            .style(move |_| text::Style { color: Some(p.text) }),
        row![
            container(text("")).width(Length::FillPortion(9)).height(Length::Fixed(8.0))
                .style(move |_| container::Style {
                    background: Some(p.accent.into()), text_color: None,
                    border: Border { color: p.accent, width: 0.0, radius: 4.0.into() },
                    shadow: Shadow::default(),
                }),
            container(text("")).width(Length::FillPortion(1)).height(Length::Fixed(8.0))
                .style(move |_| container::Style {
                    background: Some(p.inset.into()), text_color: None,
                    border: Border { color: p.border, width: 0.0, radius: 4.0.into() },
                    shadow: Shadow::default(),
                }),
        ]
        .spacing(0),
    ]
    .spacing(8);

    let panel = scrollable(
        column![
            card(p, "УРОВЕНЬ", level_info.into()),
            card(p, "СТАТИСТИКА", stats.into()),
            card(p, "ОТОБРАЖЕНИЕ", controls.into()),
            card(p, "КЛАВИШИ", legend.into()),
            card(p, "КАМПАНИЯ", progress.into()),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(320.0))
    .height(Length::Fill);

    let body = row![canvas, panel]
        .spacing(14)
        .padding(14)
        .height(Length::Fill)
        .width(Length::Fill);

    let footer = container(
        text("Iced 0.13 · canvas::Program · только внешний вид, игровая логика не реализована")
            .size(11)
            .style(move |_| text::Style { color: Some(p.muted) }),
    )
    .padding(12);

    column![header, body, footer]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn main() -> iced::Result {
    iced::application("SOKOBAN · LAB — прототип", update, view)
        .theme(|state: &State| state.iced_theme())
        .window_size(Size::new(1180.0, 780.0))
        .run()
}