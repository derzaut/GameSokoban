// src/gui/board.rs
use ggez::graphics::{Mesh, Rect};
use ggez::{Context, GameResult};

use crate::gui::scene::Scene;
use crate::gui::theme::{Kind, Pal, alpha, rgb, rgba};
use sokoban::game::{play::GameSokoban, state::Tile};

/// Строит одну Mesh для всего поля (без kick-смещения).
pub fn build_board_mesh(
    ctx: &mut Context,
    game: &GameSokoban,
    area: Rect,
    p: Pal,
    kind: Kind,
) -> Option<Mesh> {
    let mut sc = Scene::new();
    draw_board_into(&mut sc, game, area, p, kind).expect("build board geometry");
    sc.build_mesh(ctx)
}

pub fn draw_board_into(
    sc: &mut Scene,
    game: &GameSokoban,
    area: Rect,
    p: Pal,
    kind: Kind,
) -> GameResult {
    let (bx, by, bw, bh) = (area.x, area.y, area.w, area.h);
    let state = &game.state();
    let cols = state.width() as f32;
    let rows = state.height() as f32;
    let pad = 24.0;
    let tile = (((bw - pad * 2.0) / cols).min((bh - pad * 2.0) / rows)).min(80.0);
    let ox = bx + (bw - tile * cols) / 2.0;
    let oy = by + (bh - tile * rows) / 2.0;
    let sw = 1.0;

    match kind {
        Kind::Blueprint => {
            sc.rfill(bx, by, bw, bh, p.surface)?;
            for i in 0..=cols as usize {
                let x = ox + i as f32 * tile;
                sc.line(x, oy, x, oy + tile * rows, 1.0, p.grid)?;
            }
            for i in 0..=rows as usize {
                let y = oy + i as f32 * tile;
                sc.line(ox, y, ox + tile * cols, y, 1.0, p.grid)?;
            }

            sc.rstroke(ox, oy, tile * cols, tile * rows, 2.0 * sw, p.ink)?;
            sc.rstroke(
                ox - 5.0,
                oy - 5.0,
                tile * cols + 10.0,
                tile * rows + 10.0,
                1.0,
                p.border,
            )?;
        }
        Kind::Neon => {
            sc.rrfill(bx, by, bw, bh, 12.0, p.surface)?;
            sc.rrstroke(bx, by, bw, bh, 12.0, 1.5, p.border)?;
            for i in 0..=cols as usize {
                let x = ox + i as f32 * tile;
                sc.line(x, oy, x, oy + tile * rows, 1.0, p.faint)?;
            }
            for i in 0..=rows as usize {
                let y = oy + i as f32 * tile;
                sc.line(ox, y, ox + tile * cols, y, 1.0, p.faint)?;
            }
        }
        Kind::Loft => {
            sc.rrfill(bx, by, bw, bh, 14.0, p.surface)?;
            for y in 0..rows as usize {
                let c = if y % 2 == 0 {
                    p.paper
                } else {
                    rgb(p.paper.r * 0.96, p.paper.g * 0.95, p.paper.b * 0.93)
                };
                sc.rfill(ox, oy + y as f32 * tile, tile * cols, tile, c)?;
                sc.line(
                    ox,
                    oy + y as f32 * tile,
                    ox + tile * cols,
                    oy + y as f32 * tile,
                    1.0,
                    p.grid,
                )?;
            }
            sc.rrstroke(bx, by, bw, bh, 14.0, 1.5, p.border)?;
        }
    }

    for (i, cell) in state.tiles().enumerate() {
        let (x, y) = (i % state.width(), i / state.width());
        let px = ox + x as f32 * tile;
        let py = oy + y as f32 * tile;
        match cell {
            Tile::Wall => wall(sc, kind, p, px, py, tile, sw)?,
            Tile::Goal => goal(sc, kind, p, px, py, tile, sw)?,
            Tile::Box => crate_(sc, kind, p, px, py, tile, sw)?,
            Tile::Player => player(sc, kind, p, px, py, tile, sw)?,
            Tile::PlayerOnGoal => {
                goal(sc, kind, p, px, py, tile, sw)?;
                player(sc, kind, p, px, py, tile, sw)?;
            }
            Tile::BoxOnGoal => {
                goal(sc, kind, p, px, py, tile, sw)?;
                crate_on_goal(sc, kind, p, px, py, tile, sw)?;
            }
            _ => {}
        }
    }
    Ok(())
}

fn wall(sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) -> GameResult {
    match k {
        Kind::Blueprint => {
            sc.rstroke(px + 2.0, py + 2.0, t - 4.0, t - 4.0, 2.0 * sw, p.wall)?;
            sc.rstroke(px + 6.0, py + 6.0, t - 12.0, t - 12.0, 1.0, p.hatch)?;
            sc.line(px + 2.0, py + 2.0, px + t - 2.0, py + t - 2.0, 1.0, p.hatch)?;
            sc.line(px + t - 2.0, py + 2.0, px + 2.0, py + t - 2.0, 1.0, p.hatch)?;
        }
        Kind::Neon => {
            sc.rrfill(px + 1.5, py + 1.5, t - 3.0, t - 3.0, 5.0, p.wall)?;
            sc.line(px + 5.0, py + 3.0, px + t - 5.0, py + 3.0, 1.6 * sw, p.goal)?;
        }
        Kind::Loft => {
            sc.rrfill(px + 1.0, py + 1.0, t - 2.0, t - 2.0, 6.0, p.wall)?;
            sc.rrstroke(px + 1.0, py + 1.0, t - 2.0, t - 2.0, 6.0, 1.5, p.hatch)?;
            sc.line(
                px + 4.0,
                py + 4.0,
                px + t - 4.0,
                py + 4.0,
                2.0,
                rgb(0.88, 0.75, 0.56),
            )?;
            sc.line(
                px + 4.0,
                py + t * 0.5,
                px + t - 4.0,
                py + t * 0.5,
                1.0,
                p.hatch,
            )?;
        }
    }
    Ok(())
}

fn goal(sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) -> GameResult {
    let cx = px + t / 2.0;
    let cy = py + t / 2.0;
    let pulse = 0.55 + 0.35 * (2.6 + px * 0.01 + py * 0.01).sin();
    match k {
        Kind::Blueprint => {
            sc.dash_circle(cx, cy, t * 0.3, 1.6 * sw, alpha(p.goal, pulse), 0.8)?;
            sc.line(cx - t * 0.42, cy, cx - t * 0.3, cy, 1.4 * sw, p.goal)?;
            sc.line(cx + t * 0.3, cy, cx + t * 0.42, cy, 1.4 * sw, p.goal)?;
            sc.line(cx, cy - t * 0.42, cx, cy - t * 0.3, 1.4 * sw, p.goal)?;
            sc.line(cx, cy + t * 0.3, cx, cy + t * 0.42, 1.4 * sw, p.goal)?;
            sc.cfill(cx, cy, 2.0, p.goal)?;
        }
        Kind::Neon => {
            let d = t * 0.3;
            sc.poly(
                &[(cx, cy - d), (cx + d, cy), (cx, cy + d), (cx - d, cy)],
                alpha(p.goal, 0.18),
            )?;
            sc.line(cx, cy - d, cx + d, cy, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.line(cx + d, cy, cx, cy + d, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.line(cx, cy + d, cx - d, cy, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.line(cx - d, cy, cx, cy - d, 2.0 * sw, alpha(p.goal, pulse))?;
            sc.cfill(cx, cy, 2.2, p.goal)?;
        }
        Kind::Loft => {
            sc.dash_rect(
                px + t * 0.22,
                py + t * 0.22,
                t * 0.56,
                t * 0.56,
                2.0 * sw,
                alpha(p.goal, pulse),
                5.0,
            )?;
            sc.cfill(cx, cy, 2.4, p.goal)?;
        }
    }
    Ok(())
}

fn crate_(sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) -> GameResult {
    let i = t * 0.1;
    let (x, y, w, h) = (px + i, py + i, t - 2.0 * i, t - 2.0 * i);
    match k {
        Kind::Blueprint => {
            sc.rstroke(x, y, w, h, 2.4 * sw, p.crate_)?;
            sc.line(x, y, x + w, y + h, 1.4 * sw, p.crate_)?;
            sc.line(x + w, y, x, y + h, 1.4 * sw, p.crate_)?;
        }
        Kind::Neon => {
            sc.rrfill(x, y, w, h, 6.0, p.crate_)?;
            sc.rrstroke(x, y, w, h, 6.0, 2.0, rgb(0.54, 0.35, 0.0))?;
            sc.rfill(
                x + 3.0,
                py + t / 2.0 - t * 0.06,
                w - 6.0,
                t * 0.12,
                rgba(0.0, 0.0, 0.0, 0.18),
            )?;
        }
        Kind::Loft => {
            sc.rrfill(x, y, w, h, 5.0, p.crate_)?;
            sc.rrstroke(x, y, w, h, 5.0, 1.6, rgb(0.54, 0.35, 0.16))?;
            sc.line(
                px + t * 0.36,
                y,
                px + t * 0.36,
                y + h,
                1.0,
                alpha(p.hatch, 0.6),
            )?;
            sc.line(
                px + t * 0.64,
                y,
                px + t * 0.64,
                y + h,
                1.0,
                alpha(p.hatch, 0.6),
            )?;
            sc.line(x, y + h, x + w, y, t * 0.08, rgb(0.78, 0.37, 0.24))?;
        }
    }
    Ok(())
}

fn crate_on_goal(sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) -> GameResult {
    let i = t * 0.1;
    let (x, y, w, h) = (px + i, py + i, t - 2.0 * i, t - 2.0 * i);
    match k {
        Kind::Blueprint => {
            sc.rstroke(x, y, w, h, 2.4 * sw, p.crate_on_goal)?;
            sc.line(x, y, x + w, y + h, 1.4 * sw, p.crate_on_goal)?;
            sc.line(x + w, y, x, y + h, 1.4 * sw, p.crate_on_goal)?;
        }
        Kind::Neon => {
            sc.rrfill(x, y, w, h, 6.0, p.crate_on_goal)?;
            sc.rrstroke(x, y, w, h, 6.0, 2.0, rgb(0.54, 0.35, 0.0))?;
            sc.rfill(
                x + 3.0,
                py + t / 2.0 - t * 0.06,
                w - 6.0,
                t * 0.12,
                rgba(0.0, 0.0, 0.0, 0.18),
            )?;
        }
        Kind::Loft => {
            sc.rrfill(x, y, w, h, 5.0, p.crate_on_goal)?;
            sc.rrstroke(x, y, w, h, 5.0, 1.6, rgb(0.54, 0.35, 0.16))?;
            sc.line(
                px + t * 0.36,
                y,
                px + t * 0.36,
                y + h,
                1.0,
                alpha(p.hatch, 0.6),
            )?;
            sc.line(
                px + t * 0.64,
                y,
                px + t * 0.64,
                y + h,
                1.0,
                alpha(p.hatch, 0.6),
            )?;
            sc.line(x, y + h, x + w, y, t * 0.08, rgb(0.78, 0.37, 0.24))?;
        }
    }
    Ok(())
}

fn player(sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, sw: f32) -> GameResult {
    let cx = px + t / 2.0;
    let cy = py + t / 2.0 + (2.2_f32).sin() * t * 0.02;
    let r = t * 0.3;
    match k {
        Kind::Blueprint => {
            sc.cfill(cx, cy, r, alpha(p.player, 0.12))?;
            sc.cstroke(cx, cy, r, 2.4 * sw, p.player)?;
            sc.poly(
                &[
                    (cx, cy - r - 4.0),
                    (cx - r * 0.4, cy - r * 0.2),
                    (cx + r * 0.4, cy - r * 0.2),
                ],
                p.player,
            )?;
            sc.cfill(cx, cy, 2.4, p.player)?;
            sc.dash_circle(cx, cy, r * 1.3, 1.2, alpha(p.player, 0.5), 0.6)?;
        }
        Kind::Neon => {
            sc.rrfill(cx - r, cy - r, r * 2.0, r * 2.0, r * 0.4, p.player)?;
            sc.rrfill(cx - r * 0.5, cy - r * 0.7, r, r * 0.5, 3.0, p.goal)?;
            sc.cfill(cx, cy - r - 4.0, 2.4, rgb(1.0, 0.18, 0.58))?;
        }
        Kind::Loft => {
            sc.cfill(cx, cy, r, p.player)?;
            sc.cfill(cx, cy - r * 0.5, r * 0.55, rgb(0.56, 0.25, 0.14))?;
            sc.cfill(cx, cy - r * 0.2, r * 0.18, rgb(0.96, 0.92, 0.82))?;
        }
    }
    Ok(())
}
