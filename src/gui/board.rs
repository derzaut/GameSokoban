// src/gui/board.rs
use ggez::graphics::{DrawParam, Mesh, Text};
use ggez::{Context, GameResult};

use super::fx::{Vis, halo};
use super::layout::Layout;
use super::scene::{Ax, Ay, Scene, offset_dp, offset_param};
use super::theme::{Kind, Pal, Theme, alpha, rgb};
use sokoban::game::{play::GameSokoban, state::Tile};

pub struct LevelInfo {
    pub no: usize,
    pub total: usize,
}

pub struct StaticLayer {
    pub mesh: Mesh,
    pub texts: Vec<(Text, DrawParam)>,
}

impl StaticLayer {
    pub fn draw(&self, canvas: &mut ggez::graphics::Canvas, off: [f32; 2]) {
        canvas.draw(&self.mesh, offset_param(off));
        for (t, dp) in &self.texts {
            canvas.draw(t, offset_dp(dp, off));
        }
    }
}

pub fn build_static_layer(
    ctx: &mut Context,
    game: &GameSokoban,
    layout: Layout,
    theme: Theme,
    level: LevelInfo,
) -> GameResult<StaticLayer> {
    let mut sc = Scene::new();
    draw_static_into(&mut sc, game, layout, theme)?;
    if theme.kind() == Kind::Blueprint {
        annotations(ctx, &mut sc, theme.pal(), layout, level)?;
    }
    // build_mesh берёт &self, поэтому сначала меш, потом забираем texts
    let mesh = sc.build_mesh(ctx);
    let texts = sc.texts;
    Ok(StaticLayer { mesh, texts })
}

pub fn draw_static_into(
    sc: &mut Scene,
    game: &GameSokoban,
    layout: Layout,
    theme: Theme,
) -> GameResult {
    let p = theme.pal();
    let (ax, ay, aw, ah) = (layout.area.x, layout.area.y, layout.area.w, layout.area.h);
    let state = game.state();
    let (ox, oy, tile) = (layout.ox, layout.oy, layout.tile);
    let (bw, bh) = (tile * layout.cols as f32, tile * layout.rows as f32);
    let sw = 1.0;

    match theme.kind() {
        Kind::Blueprint => {
            sc.rfill(ax, ay, aw, ah, p.surface)?;
            for i in 0..=layout.cols {
                let x = ox + i as f32 * tile;
                sc.line(x, oy, x, oy + bh, 1.0, p.grid)?;
            }
            for i in 0..=layout.rows {
                let y = oy + i as f32 * tile;
                sc.line(ox, y, ox + bw, y, 1.0, p.grid)?;
            }

            sc.rstroke(ox, oy, bw, bh, 2.0 * sw, p.ink)?;
            sc.rstroke(ox - 5.0, oy - 5.0, bw + 10.0, bh + 10.0, 1.0, p.border)?;
        }
        Kind::Neon => {
            sc.rrfill(ax, ay, aw, ah, 12.0, p.surface)?;
            sc.rrstroke(ax, ay, aw, ah, 12.0, 1.5, p.border)?;

            for i in 0..=layout.cols {
                let x = ox + i as f32 * tile;
                sc.line(x, oy, x, oy + bh, 1.0, p.faint)?;
            }
            for i in 0..=layout.rows {
                let y = oy + i as f32 * tile;
                sc.line(ox, y, ox + bw, y, 1.0, p.faint)?;
            }
        }
        Kind::Loft => {
            sc.rrfill(ax, ay, aw, ah, 14.0, p.surface)?;
            for y in 0..layout.rows {
                let c = if y % 2 == 0 {
                    p.paper
                } else {
                    rgb(p.paper.r * 0.96, p.paper.g * 0.95, p.paper.b * 0.93)
                };
                sc.rfill(ox, oy + y as f32 * tile, bw, tile, c)?;
                sc.line(
                    ox,
                    oy + y as f32 * tile,
                    ox + bw,
                    oy + y as f32 * tile,
                    1.0,
                    p.grid,
                )?;
            }
            sc.rrstroke(ax, ay, aw, ah, 14.0, 1.5, p.border)?;
        }
    }

    for (i, cell) in state.tiles().enumerate() {
        let (x, y) = (i % state.width(), i / state.width());
        let px = ox + x as f32 * tile;
        let py = oy + y as f32 * tile;
        if cell == Tile::Wall {
            wall(sc, theme, px, py, tile, sw)?;
        }
    }
    Ok(())
}

fn wall(sc: &mut Scene, theme: Theme, px: f32, py: f32, t: f32, sw: f32) -> GameResult {
    let p = theme.pal();
    match theme.kind() {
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
    level: LevelInfo,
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
        let tw = (t * 3.0).min(bw * 0.55);
        let th = t * 0.8;
        let tx = lay.ox + bw - tw;
        let ty = lay.oy + bh - th - 6.0;
        sc.line(tx, ty + th / 2.0, tx + tw, ty + th / 2.0, 1.0, p.ink)?;
        sc.txt_lt(
            &format!("СКЛАД-{:02}", level.no),
            tx + 7.0,
            ty + th * 0.14,
            fs * 0.9,
            p.ink,
        );
        sc.txt_lt(
            &format!("М 1:50 · ЛИСТ {}/{}", level.no, level.total),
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
    theme: Theme,
    time: f32,
    goal_flash: f32,
) -> GameResult {
    let state = game.state();
    let tile = layout.tile;
    let p = theme.pal();

    // цели pulsируют по настоящему времени
    let w = state.width().max(1);
    for (i, cell) in state.tiles().enumerate() {
        if !matches!(cell, Tile::Goal | Tile::PlayerOnGoal | Tile::BoxOnGoal) {
            continue;
        }
        let (px, py) = layout.cell((i % w) as f32, (i / w) as f32);
        goal(sc, theme, px, py, layout.tile, time)?;
    }

    for e in &vis.crates {
        let (px, py) = layout.cell(e.x, e.y);
        let c = e.tx.round() as usize;
        let r = e.ty.round() as usize;
        let on_goal =
            r < state.height() && c < state.width() && matches!(state.row(r)[c], Tile::BoxOnGoal);
        crate_(sc, theme, px, py, tile, on_goal, false, time)?;
        if on_goal && goal_flash > 0.0 {
            let (cx, cy) = layout.cell_center(e.x, e.y);
            halo(sc, cx, cy, tile * 0.42, p.crate_on_goal, goal_flash)?;
        }
    }

    let (px, py) = layout.cell(vis.player.x, vis.player.y);
    player(sc, theme, px, py, tile, false, time)?;
    Ok(())
}

fn goal(sc: &mut Scene, theme: Theme, px: f32, py: f32, t: f32, time: f32) -> GameResult {
    let p = theme.pal();
    let cx = px + t / 2.0;
    let cy = py + t / 2.0;
    let pulse = 0.55 + 0.35 * (time * 2.6 + px * 0.01 + py * 0.01).sin();
    match theme.kind() {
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
    theme: Theme,
    px: f32,
    py: f32,
    t: f32,
    on_goal: bool,
    wire: bool,
    time: f32,
) -> GameResult {
    let p = theme.pal();
    let i = t * 0.1;
    let (x, y, w, h) = (px + i, py + i, t - 2.0 * i, t - 2.0 * i);
    let body = if on_goal { p.crate_on_goal } else { p.crate_ };

    if wire {
        sc.dash_rect(x, y, w, h, 2.0, body, 5.0)?;
        return Ok(());
    }
    match theme.kind() {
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
    theme: Theme,
    px: f32,
    py: f32,
    t: f32,
    wire: bool,
    time: f32,
) -> GameResult {
    let p = theme.pal();
    let cx = px + t / 2.0;
    let cy = py + t / 2.0 + (time * 2.2).sin() * t * 0.025;
    let r = t * 0.3;
    match theme.kind() {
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
