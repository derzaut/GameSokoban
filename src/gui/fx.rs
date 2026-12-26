// src/gui/fx.rs — динамический слой: слайдинг сущностей, частицы, пыль.
use super::layout::Layout;
use crate::gui::scene::Scene;
use crate::gui::theme::{Pal, alpha};
use ggez::GameResult;
use ggez::graphics::Color;
use sokoban::game::state::{State, Tile};

/// Экспоненциальное сглаживание, независимое от частоты кадров.
pub fn damp(cur: f32, target: f32, dt: f32, rate: f32) -> f32 {
    cur + (target - cur) * (1.0 - (-dt * rate).exp())
}

fn hash(n: f32) -> f32 {
    let s = (n * 127.1).sin() * 43758.5453;
    s - s.floor()
}

#[derive(Clone, Copy)]
pub struct Entity {
    pub x: f32,
    pub y: f32, // визуальная позиция (col, row)
    pub tx: f32,
    pub ty: f32, // логическая цель
}

impl Entity {
    fn at(x: f32, y: f32) -> Self {
        Self { x, y, tx: x, ty: y }
    }
    fn advance(&mut self, dt: f32) {
        self.x = damp(self.x, self.tx, dt, 18.0);
        self.y = damp(self.y, self.ty, dt, 18.0);
    }
    fn settled(&self) -> bool {
        (self.x - self.tx).abs() < 0.002 && (self.y - self.ty).abs() < 0.002
    }
}

/// Визуальные позиции игрока и ящиков. Логика остаётся в State,
/// здесь только интерполяция к её текущему состоянию.
pub struct Vis {
    pub player: Entity,
    pub crates: Vec<Entity>,
}

impl Vis {
    pub fn snap(state: &State) -> Self {
        let (pr, pc) = state.player();
        let crates = logical_crates(state)
            .into_iter()
            .map(|(x, y)| Entity::at(x, y))
            .collect();
        Self {
            player: Entity::at(pc as f32, pr as f32),
            crates,
        }
    }

    /// Перенацеливает визуальные сущности на текущую логику.
    /// Сопоставление по ближайшей ПРЕЖНЕЙ цели — незатронутые ящики
    /// получают дистанцию 0, поэтому перескоков не бывает.
    pub fn retarget(&mut self, state: &State) -> Option<(f32, f32)> {
        let new = logical_crates(state);
        let old: Vec<(f32, f32)> = self.crates.iter().map(|e| (e.tx, e.ty)).collect();

        if old.len() != new.len() {
            *self = Vis::snap(state);
            let (pr, pc) = state.player();
            return Some((pc as f32, pr as f32)); // сигнал «перестройка»
        }

        let removed: Vec<(f32, f32)> = old.iter().copied().filter(|p| !new.contains(p)).collect();
        let added: Vec<(f32, f32)> = new.iter().copied().filter(|p| !old.contains(p)).collect();

        let moved = match (removed.as_slice(), added.as_slice()) {
            ([from], [to]) => {
                // Точное знание: ящик с целью from теперь имеет цель to
                for e in &mut self.crates {
                    if (e.tx, e.ty) == *from {
                        e.tx = to.0;
                        e.ty = to.1;
                        break;
                    }
                }
                Some(*to)
            }
            ([], []) => None, // ящики не двигались
            _ => {
                // Неожиданное расхождение — снапимся, чтобы не плясать
                *self = Vis::snap(state);
                None
            }
        };

        let (pr, pc) = state.player();
        self.player.tx = pc as f32;
        self.player.ty = pr as f32;
        moved
    }

    pub fn advance(&mut self, dt: f32) {
        self.player.advance(dt);
        for c in &mut self.crates {
            c.advance(dt);
        }
    }

    pub fn settled(&self) -> bool {
        self.player.settled() && self.crates.iter().all(|c| c.settled())
    }
}

pub fn logical_crates(state: &State) -> Vec<(f32, f32)> {
    let w = state.width().max(1);
    state
        .tiles()
        .enumerate()
        .filter(|(_, t)| matches!(t, Tile::Box | Tile::BoxOnGoal))
        .map(|(i, _)| ((i % w) as f32, (i / w) as f32))
        .collect()
}

/* ---------- частицы ---------- */

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Spark,
    Chip,
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    g: f32,
    life: f32,
    max: f32,
    size: f32,
    color: Color,
    rot: f32,
    vr: f32,
    shape: Shape,
}

struct Mote {
    x: f32,
    y: f32,
    v: f32,
    s: f32,
    tw: f32,
}

const MAX_PARTICLES: usize = 420;

pub struct Fx {
    parts: Vec<Particle>,
    motes: Vec<Mote>,
}

impl Fx {
    pub fn new() -> Self {
        let motes = (0..28)
            .map(|i| {
                let i = i as f32;
                Mote {
                    x: hash(i),
                    y: hash(i + 50.0),
                    v: 0.015 + hash(i + 90.0) * 0.045,
                    s: 0.7 + hash(i + 130.0) * 1.6,
                    tw: hash(i + 170.0) * std::f32::consts::TAU,
                }
            })
            .collect();
        Self {
            parts: Vec::new(),
            motes,
        }
    }

    pub fn clear(&mut self) {
        self.parts.clear();
    }

    /// Всплеск при постановке ящика на цель. Координаты — в клетках.
    pub fn burst(&mut self, col: f32, row: f32, color: Color) {
        for i in 0..18 {
            let i = i as f32;
            let a = hash(i + col * 3.1 + row * 7.7) * std::f32::consts::TAU;
            let v = 1.6 + hash(i + 11.0) * 3.4;
            self.parts.push(Particle {
                x: col + 0.5,
                y: row + 0.5,
                vx: a.cos() * v,
                vy: a.sin() * v - 1.4,
                g: 5.0,
                life: 0.0,
                max: 0.38 + hash(i + 23.0) * 0.35,
                size: 0.045 + hash(i + 31.0) * 0.05,
                color,
                rot: 0.0,
                vr: 0.0,
                shape: Shape::Spark,
            });
        }
        self.trim();
    }

    /// Конфетти на победу. Координаты — в клетках.
    pub fn confetti(&mut self, cols: f32, colors: &[Color]) {
        if colors.is_empty() {
            return;
        }
        for i in 0..110 {
            let i = i as f32;
            self.parts.push(Particle {
                x: hash(i) * cols,
                y: -0.6 - hash(i + 5.0) * 2.0,
                vx: (hash(i + 9.0) - 0.5) * 1.8,
                vy: 1.2 + hash(i + 13.0) * 2.6,
                g: 2.8,
                life: 0.0,
                max: 1.9 + hash(i + 17.0) * 1.2,
                size: 0.08 + hash(i + 21.0) * 0.07,
                color: colors[(hash(i + 29.0) * colors.len() as f32) as usize % colors.len()],
                rot: hash(i + 33.0) * 6.28,
                vr: (hash(i + 37.0) - 0.5) * 9.0,
                shape: Shape::Chip,
            });
        }
        self.trim();
    }

    fn trim(&mut self) {
        if self.parts.len() > MAX_PARTICLES {
            let drop = self.parts.len() - MAX_PARTICLES;
            self.parts.drain(0..drop);
        }
    }

    pub fn step(&mut self, dt: f32, rows: f32) {
        let mut i = 0;
        while i < self.parts.len() {
            let p = &mut self.parts[i];
            p.life += dt;
            p.vy += p.g * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.rot += p.vr * dt;
            if p.life >= p.max || p.y > rows + 2.0 {
                self.parts.swap_remove(i);
            } else {
                i += 1;
            }
        }
        for m in &mut self.motes {
            m.y -= m.v * dt;
            if m.y < -0.02 {
                m.y = 1.02;
                m.x = hash(m.tw + m.y * 13.0);
            }
        }
    }

    pub fn draw_motes(
        &self,
        sc: &mut Scene,
        area: ggez::graphics::Rect,
        p: Pal,
        time: f32,
    ) -> GameResult {
        for m in &self.motes {
            let a = (0.05 + 0.08 * (time * 1.3 + m.tw).sin()).max(0.0);
            sc.cfill(
                area.x + m.x * area.w,
                area.y + m.y * area.h,
                m.s,
                alpha(p.accent, a),
            )?;
        }
        Ok(())
    }

    pub fn draw_parts(&self, sc: &mut Scene, layout: &Layout) -> GameResult {
        for q in &self.parts {
            let a = (1.0 - q.life / q.max).clamp(0.0, 1.0);
            let (px, py) = layout.cell(q.x, q.y);
            let s = q.size * layout.tile;
            match q.shape {
                Shape::Spark => {
                    sc.cfill(px, py, s, alpha(q.color, a))?;
                    sc.cfill(px, py, s * 2.2, alpha(q.color, a * 0.18))?;
                }
                Shape::Chip => {
                    let (sn, cs) = q.rot.sin_cos();
                    let hw = s * 0.5;
                    let hh = s * 0.32;
                    let pt = |dx: f32, dy: f32| (px + dx * cs - dy * sn, py + dx * sn + dy * cs);
                    sc.poly(
                        &[pt(-hw, -hh), pt(hw, -hh), pt(hw, hh), pt(-hw, hh)],
                        alpha(q.color, a),
                    )?;
                }
            }
        }
        Ok(())
    }
}

/// Краткая вспышка вокруг ящика, только что вставшего на цель.
pub fn halo(sc: &mut Scene, cx: f32, cy: f32, r: f32, c: Color, k: f32) -> GameResult {
    if k <= 0.0 {
        return Ok(());
    }
    sc.cstroke(
        cx,
        cy,
        r * (1.0 + (1.0 - k) * 0.8),
        2.0 * k,
        alpha(c, k * 0.7),
    )?;
    Ok(())
}
