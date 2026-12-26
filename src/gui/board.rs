// src/gui/board.rs
use ggez::graphics::Mesh;
use ggez::{Context, GameResult};

use super::fx::Vis;
use super::layout::Layout;
use super::scene::Scene;
use super::theme::{Kind, Pal, alpha, rgb, rgba};
use sokoban::game::{play::GameSokoban, state::Tile};

pub fn build_static_mesh(
    ctx: &mut Context,
    game: &GameSokoban,
    layout: Layout,
    p: Pal,
    kind: Kind,
) -> GameResult<Mesh> {
    let mut sc = Scene::new();
    draw_static_into(&mut sc, game, layout, p, kind)?;
    Ok(sc.build_mesh(ctx))
}

pub fn draw_static_into(
    sc: &mut Scene,
    game: &GameSokoban,
    layout: Layout,
    p: Pal,
    kind: Kind,
    grid: bool,
) -> GameResult {
    let (bx, by, bw, bh) = (layout.area.x, layout.area.y, layout.area.w, layout.area.h);
    let state = game.state();
    let cols = state.width() as f32;
    let rows = state.height() as f32;
    let (ox, oy, tile) = (layout.ox, layout.oy, layout.tile);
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
        if cell == Tile::Wall {
            wall(sc, kind, p, px, py, tile, sw)?;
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

fn annotations(
    ctx: &mut Context,
    sc: &mut Scene,
    p: Pal,
    lay: Layout,
    level_no: usize,
    level_total: usize,
) -> GameResult {
    let t = lay.tile;
    let fs = (t * 0.24).clamp(8.0, 12.0);
    let letters = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    for x in 0..lay.cols.min(letters.len()) {
        sc.txt(
            ctx,
            &letters[x..x + 1],
            lay.ox + (x as f32 + 0.5) * t,
            lay.oy - 14.0,
            fs,
            p.muted,
            Ax::C,
            Ay::C,
        )?;
    }
    for y in 0..lay.rows {
        sc.txt(
            ctx,
            &(y + 1).to_string(),
            lay.ox - 14.0,
            lay.oy + (y as f32 + 0.5) * t,
            fs,
            p.muted,
            Ax::C,
            Ay::C,
        )?;
    }
    if t > 22.0 {
        let bw = t * lay.cols as f32;
        let bh = t * lay.rows as f32;
        let tw = (t * 3.2).min(bw * 0.55);
        let th = t * 0.8;
        let tx = lay.ox + bw - tw - 6.0;
        let ty = lay.oy + bh - th - 6.0;
        sc.rstroke(tx, ty, tw, th, 1.2, p.ink)?;
        sc.line(tx, ty + th / 2.0, tx + tw, ty + th / 2.0, 1.0, p.ink)?;
        sc.txt_lt(
            &format!("СКЛАД-{:02}", level_no),
            tx + 7.0,
            ty + th * 0.14,
            fs * 0.9,
            p.ink,
        );
        sc.txt_lt(
            &format!("М 1:50 · ЛИСТ {}/{}", level_no, level_total),
            tx + 7.0,
            ty + th * 0.60,
            fs * 0.78,
            p.ink,
        );
    }
    Ok(())
}

pub fn draw_dynamic_into(
    sc: &mut Scene,
    game: &GameSokoban,
    vis: &Vis,
    layout: Layout,
    p: Pal,
    kind: Kind,
    time: f32,
) -> GameResult {
    let state = game.state();
    let tile = layout.tile;

    // цели pulsируют по настоящему времени
    let w = state.width().max(1);
    for (i, cell) in state.tiles().enumerate() {
        if !matches!(cell, Tile::Goal | Tile::PlayerOnGoal | Tile::BoxOnGoal) {
            continue;
        }
        let (px, py) = layout.cell((i % w) as f32, (i / w) as f32);
        goal(sc, kind, p, px, py, layout.tile, time)?;
    }

    for e in &vis.crates {
        let (px, py) = layout.cell(e.x, e.y);
        let c = e.tx.round() as usize;
        let r = e.ty.round() as usize;
        let on_goal =
            r < state.height() && c < state.width() && matches!(state.row(r)[c], Tile::BoxOnGoal);
        crate_(sc, kind, p, px, py, tile, on_goal, false, time)?;
    }

    let (px, py) = layout.cell(vis.player.x, vis.player.y);
    player(sc, kind, p, px, py, tile, false, time)?;
    Ok(())
}

fn goal(sc: &mut Scene, k: Kind, p: Pal, px: f32, py: f32, t: f32, time: f32) -> GameResult {
    let cx = px + t / 2.0;
    let cy = py + t / 2.0;
    let pulse = 0.55 + 0.35 * (time * 2.6 + px * 0.01 + py * 0.01).sin();
    match k {
        Kind::Blueprint => {
            sc.dash_circle(cx, cy, t * 0.3, 1.6, alpha(p.goal, pulse), time * 0.8)?;
            sc.line(cx - t * 0.42, cy, cx - t * 0.3, cy, 1.4, p.goal)?;
            sc.line(cx + t * 0.3, cy, cx + t * 0.42, cy, 1.4, p.goal)?;
            sc.line(cx, cy - t * 0.42, cx, cy - t * 0.3, 1.4, p.goal)?;
            sc.line(cx, cy + t * 0.3, cx, cy + t * 0.42, 1.4, p.goal)?;
            sc.cfill(cx, cy, 2.0, p.goal)?;
        }
        Kind::Neon => {
            let d = t * 0.3;
            sc.poly(
                &[(cx, cy - d), (cx + d, cy), (cx, cy + d), (cx - d, cy)],
                alpha(p.goal, 0.18),
            )?;
            let c = alpha(p.goal, pulse);
            sc.line(cx, cy - d, cx + d, cy, 2.0, c)?;
            sc.line(cx + d, cy, cx, cy + d, 2.0, c)?;
            sc.line(cx, cy + d, cx - d, cy, 2.0, c)?;
            sc.line(cx - d, cy, cx, cy - d, 2.0, c)?;
            sc.cfill(cx, cy, 2.2, p.goal)?;
        }
        Kind::Loft => {
            sc.dash_rect(
                px + t * 0.22,
                py + t * 0.22,
                t * 0.56,
                t * 0.56,
                2.0,
                alpha(p.goal, pulse),
                5.0,
            )?;
            sc.cfill(cx, cy, 2.4, p.goal)?;
        }
    }
    Ok(())
}

fn crate_(
    sc: &mut Scene,
    k: Kind,
    p: Pal,
    px: f32,
    py: f32,
    t: f32,
    on_goal: bool,
    wire: bool,
    time: f32,
) -> GameResult {
    let i = t * 0.1;
    let (x, y, w, h) = (px + i, py + i, t - 2.0 * i, t - 2.0 * i);
    let body = if on_goal { p.crate_on_goal } else { p.crate_ };

    if wire {
        sc.dash_rect(x, y, w, h, 2.0, body, 5.0)?;
        return Ok(());
    }
    match k {
        Kind::Blueprint => {
            if on_goal {
                let g = 0.30 + 0.18 * (time * 3.0).sin();
                sc.rfill(x, y, w, h, alpha(body, g * 0.35))?;
            }
            sc.rstroke(x, y, w, h, 2.4, body)?;
            sc.line(x, y, x + w, y + h, 1.4, body)?;
            sc.line(x + w, y, x, y + h, 1.4, body)?;
        }
        Kind::Neon => {
            if on_goal {
                let g = 0.35 + 0.25 * (time * 3.0).sin();
                sc.rrfill(
                    x - 3.0,
                    y - 3.0,
                    w + 6.0,
                    h + 6.0,
                    8.0,
                    alpha(body, g * 0.30),
                )?;
            }
            sc.rrfill(x, y, w, h, 6.0, body)?;
            sc.rrstroke(x, y, w, h, 6.0, 2.0, p.crate_edge)?;
            sc.rfill(
                x + 3.0,
                py + t / 2.0 - t * 0.06,
                (w - 6.0).max(0.0),
                t * 0.12,
                alpha(rgb(0.0, 0.0, 0.0), 0.18),
            )?;
        }
        Kind::Loft => {
            sc.rrfill(x, y, w, h, 5.0, body)?;
            sc.rrstroke(x, y, w, h, 5.0, 1.6, p.crate_edge)?;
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
            sc.line(
                x,
                y + h,
                x + w,
                y,
                (t * 0.08).max(1.0),
                if on_goal { p.good } else { p.accent },
            )?;
        }
    }
    Ok(())
}

fn player(
    sc: &mut Scene,
    k: Kind,
    p: Pal,
    px: f32,
    py: f32,
    t: f32,
    wire: bool,
    time: f32,
) -> GameResult {
    let cx = px + t / 2.0;
    let cy = py + t / 2.0 + (time * 2.2).sin() * t * 0.025;
    let r = t * 0.3;
    match k {
        Kind::Blueprint => {
            if wire {
                sc.dash_circle(cx, cy, r, 2.0, p.player, 0.0)?;
                return Ok(());
            }
            sc.cfill(cx, cy, r, alpha(p.player, 0.12))?;
            sc.cstroke(cx, cy, r, 2.4, p.player)?;
            sc.poly(
                &[
                    (cx, cy - r - 4.0),
                    (cx - r * 0.4, cy - r * 0.2),
                    (cx + r * 0.4, cy - r * 0.2),
                ],
                p.player,
            )?;
            sc.cfill(cx, cy, 2.4, p.player)?;
            sc.dash_circle(cx, cy, r * 1.3, 1.2, alpha(p.player, 0.5), time * 0.6)?;
        }
        Kind::Neon => {
            if wire {
                sc.dash_rect(cx - r, cy - r, r * 2.0, r * 2.0, 2.0, p.player, 5.0)?;
                return Ok(());
            }
            sc.rrfill(cx - r, cy - r, r * 2.0, r * 2.0, r * 0.4, p.player)?;
            sc.rrfill(cx - r * 0.5, cy - r * 0.7, r, r * 0.5, 3.0, p.goal)?;
            let blink = 0.55 + 0.45 * (time * 4.0).sin();
            sc.cfill(cx, cy - r - 4.0, 2.4, alpha(rgb(1.0, 0.18, 0.58), blink))?;
        }
        Kind::Loft => {
            if wire {
                sc.dash_circle(cx, cy, r, 2.0, p.player, 0.0)?;
                return Ok(());
            }
            sc.cfill(cx, cy, r, p.player)?;
            sc.cfill(cx, cy - r * 0.5, r * 0.55, rgb(0.56, 0.25, 0.14))?;
            sc.cfill(cx, cy - r * 0.2, r * 0.18, rgb(0.96, 0.92, 0.82))?;
        }
    }
    Ok(())
}
