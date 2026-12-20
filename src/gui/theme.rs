// src/gui/theme.rs
use ggez::graphics::Color;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Blueprint,
    Neon,
    Loft,
}

#[derive(Clone, Copy)]
pub struct Pal {
    pub paper: Color,
    pub ink: Color,
    pub faint: Color,
    pub grid: Color,
    pub wall: Color,
    pub hatch: Color,
    pub goal: Color,
    pub crate_: Color,
    pub crate_on_goal: Color,
    pub player: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub surface: Color,
    pub inset: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
}
pub fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.0)
}
pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new(r, g, b, a)
}
pub fn alpha(c: Color, a: f32) -> Color {
    rgba(c.r, c.g, c.b, a)
}

#[derive(Clone, Copy)]
pub enum Ax {
    L,
    C,
    R,
}
#[derive(Clone, Copy)]
pub enum Ay {
    T,
    C,
}
pub const TAU: f32 = std::f32::consts::TAU;

pub fn pal(k: Kind) -> Pal {
    match k {
        Kind::Blueprint => Pal {
            paper: rgb(0.071, 0.235, 0.494),
            ink: rgb(0.88, 0.94, 1.0),
            faint: rgba(0.86, 0.93, 1.0, 0.06),
            grid: rgba(0.86, 0.93, 1.0, 0.13),
            wall: rgba(0.90, 0.95, 1.0, 0.92),
            hatch: rgba(0.86, 0.93, 1.0, 0.30),
            goal: rgb(0.62, 0.85, 1.0),
            crate_: rgb(1.0, 0.79, 0.30),
            crate_on_goal: rgb(0.04, 0.97, 0.04),
            player: rgb(0.95, 0.97, 1.0),
            accent: rgb(0.62, 0.85, 1.0),
            on_accent: rgb(0.03, 0.15, 0.31),
            surface: rgb(0.050, 0.170, 0.380),
            inset: rgb(0.040, 0.140, 0.330),
            border: rgba(0.75, 0.86, 1.0, 0.30),
            text: rgb(0.92, 0.95, 1.0),
            muted: rgb(0.62, 0.73, 0.91),
        },
        Kind::Neon => Pal {
            paper: rgb(0.043, 0.055, 0.10),
            ink: rgb(0.91, 0.93, 1.0),
            faint: rgba(0.50, 0.60, 1.0, 0.06),
            grid: rgba(0.50, 0.60, 1.0, 0.10),
            wall: rgb(0.17, 0.22, 0.40),
            hatch: rgba(0.13, 0.83, 0.93, 0.50),
            goal: rgb(0.13, 0.83, 0.93),
            crate_: rgb(1.0, 0.69, 0.13),
            crate_on_goal: rgb(0.04, 0.97, 0.04),
            player: rgb(0.90, 0.92, 1.0),
            accent: rgb(0.13, 0.83, 0.93),
            on_accent: rgb(0.02, 0.07, 0.10),
            surface: rgb(0.067, 0.090, 0.180),
            inset: rgb(0.050, 0.070, 0.140),
            border: rgb(0.16, 0.21, 0.38),
            text: rgb(0.91, 0.93, 1.0),
            muted: rgb(0.55, 0.58, 0.72),
        },
        Kind::Loft => Pal {
            paper: rgb(0.937, 0.890, 0.796),
            ink: rgb(0.23, 0.17, 0.12),
            faint: rgba(0.55, 0.42, 0.25, 0.10),
            grid: rgba(0.55, 0.42, 0.25, 0.18),
            wall: rgb(0.63, 0.49, 0.28),
            hatch: rgba(0.54, 0.42, 0.24, 0.50),
            goal: rgb(0.49, 0.61, 0.42),
            crate_: rgb(0.78, 0.54, 0.27),
            crate_on_goal: rgb(0.04, 0.97, 0.04),
            player: rgb(0.78, 0.37, 0.24),
            accent: rgb(0.78, 0.37, 0.24),
            on_accent: rgb(0.98, 0.95, 0.89),
            surface: rgb(0.980, 0.953, 0.890),
            inset: rgb(0.960, 0.920, 0.840),
            border: rgb(0.85, 0.77, 0.61),
            text: rgb(0.23, 0.17, 0.12),
            muted: rgb(0.54, 0.45, 0.33),
        },
    }
}
