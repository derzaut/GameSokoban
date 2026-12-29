// src/gui/scene.rs
use ggez::graphics::{
    Color, DrawMode, DrawParam, Mesh, MeshBuilder, Rect, Text, TextFragment, Transform,
};
use ggez::mint::Point2;
use ggez::{Context, GameResult};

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

#[derive(Clone, Copy)]
pub struct Align {
    pub x: Ax,
    pub y: Ay,
}

impl Default for Align {
    fn default() -> Self {
        Self { x: Ax::L, y: Ay::T }
    }
}

pub struct TextStyle {
    pub size: f32,
    pub color: Color,
    pub align: Align,
}

pub const TAU: f32 = std::f32::consts::TAU;

#[derive(Default)]
pub struct Scene {
    builder: MeshBuilder,
    pub texts: Vec<(Text, DrawParam)>,
    has_geom: bool,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    /// Линия как полигон-квад (безопасно для любой версии 0.10).
    fn line_quad(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, lw: f32, c: Color) -> GameResult {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1e-6 {
            return Ok(());
        }
        let nx = -dy / len * lw * 0.5;
        let ny = dx / len * lw * 0.5;
        let pts = [
            Point2 {
                x: x1 + nx,
                y: y1 + ny,
            },
            Point2 {
                x: x2 + nx,
                y: y2 + ny,
            },
            Point2 {
                x: x2 - nx,
                y: y2 - ny,
            },
            Point2 {
                x: x1 - nx,
                y: y1 - ny,
            },
        ];
        self.builder.polygon(DrawMode::fill(), &pts, c)?;
        self.has_geom = true;
        Ok(())
    }

    pub fn rfill(&mut self, x: f32, y: f32, w: f32, h: f32, c: Color) -> GameResult {
        self.builder
            .rectangle(DrawMode::fill(), Rect::new(x, y, w, h), c)?;
        self.has_geom = true;
        Ok(())
    }
    pub fn rstroke(&mut self, x: f32, y: f32, w: f32, h: f32, lw: f32, c: Color) -> GameResult {
        self.builder
            .rectangle(DrawMode::stroke(lw), Rect::new(x, y, w, h), c)?;
        self.has_geom = true;
        Ok(())
    }
    pub fn rrfill(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) -> GameResult {
        self.builder
            .rounded_rectangle(DrawMode::fill(), Rect::new(x, y, w, h), r, c)?;
        self.has_geom = true;
        Ok(())
    }
    pub fn rrstroke(&mut self, rect: Rect, r: f32, lw: f32, c: Color) -> GameResult {
        self.builder
            .rounded_rectangle(DrawMode::stroke(lw), rect, r, c)?;
        self.has_geom = true;
        Ok(())
    }
    pub fn cfill(&mut self, cx: f32, cy: f32, r: f32, c: Color) -> GameResult {
        self.builder
            .circle(DrawMode::fill(), Point2 { x: cx, y: cy }, r, 0.5, c)?;
        self.has_geom = true;
        Ok(())
    }
    pub fn cstroke(&mut self, cx: f32, cy: f32, r: f32, lw: f32, c: Color) -> GameResult {
        self.builder
            .circle(DrawMode::stroke(lw), Point2 { x: cx, y: cy }, r, 0.5, c)?;
        self.has_geom = true;
        Ok(())
    }
    pub fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, lw: f32, c: Color) -> GameResult {
        self.line_quad(x1, y1, x2, y2, lw, c)
    }
    pub fn poly(&mut self, pts: &[(f32, f32)], c: Color) -> GameResult {
        let p: Vec<Point2<f32>> = pts.iter().map(|&(x, y)| Point2 { x, y }).collect();
        self.builder.polygon(DrawMode::fill(), &p, c)?;
        self.has_geom = true;
        Ok(())
    }
    pub fn dash_circle(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        lw: f32,
        c: Color,
        phase: f32,
    ) -> GameResult {
        let n = 14;
        for i in 0..n {
            let a0 = phase + (i as f32 / n as f32) * TAU;
            let a1 = a0 + (TAU / n as f32) * 0.55;
            self.line_quad(
                cx + a0.cos() * r,
                cy + a0.sin() * r,
                cx + a1.cos() * r,
                cy + a1.sin() * r,
                lw,
                c,
            )?;
        }
        Ok(())
    }
    pub fn dash_rect(&mut self, rect: Rect, lw: f32, c: Color, d: f32) -> GameResult {
        let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
        let mut xx = x;
        while xx < x + w {
            let xe = (xx + d).min(x + w);
            self.line_quad(xx, y, xe, y, lw, c)?;
            self.line_quad(xx, y + h, xe, y + h, lw, c)?;
            xx = xe + d;
        }
        let mut yy = y;
        while yy < y + h {
            let ye = (yy + d).min(y + h);
            self.line_quad(x, yy, x, ye, lw, c)?;
            self.line_quad(x + w, yy, x + w, ye, lw, c)?;
            yy = ye + d;
        }
        Ok(())
    }

    pub fn txt(
        &mut self,
        ctx: &mut Context,
        s: &str,
        x: f32,
        y: f32,
        style: TextStyle,
    ) -> GameResult {
        let t = Text::new(
            TextFragment::new(s.to_string())
                .color(style.color)
                .scale(style.size),
        );
        // measure нужен только для не-L/T выравнивания
        let (dx, dy) = match (style.align.x, style.align.y) {
            (Ax::L, Ay::T) => (0.0, 0.0),
            _ => {
                let b = t.measure(ctx)?;
                let dx = match style.align.x {
                    Ax::L => 0.0,
                    Ax::C => -b.x * 0.5,
                    Ax::R => -b.x,
                };
                let dy = match style.align.y {
                    Ay::T => 0.0,
                    Ay::C => -b.y * 0.5,
                };
                (dx, dy)
            }
        };
        self.texts
            .push((t, DrawParam::default().dest([x + dx, y + dy])));
        Ok(())
    }

    pub fn txt_lt(&mut self, s: &str, x: f32, y: f32, size: f32, c: Color) {
        let t = Text::new(TextFragment::new(s.to_string()).color(c).scale(size));
        self.texts.push((t, DrawParam::default().dest([x, y])));
    }

    /// Собирает Mesh из накопленной геометрии, не потребляя Scene.
    pub fn build_mesh(&self, ctx: &mut Context) -> Mesh {
        let data = self.builder.build();
        Mesh::from_data(ctx, data)
    }

    pub fn finish_at(
        self,
        ctx: &mut Context,
        canvas: &mut ggez::graphics::Canvas,
        offset: [f32; 2],
    ) -> GameResult {
        if self.has_geom {
            let mesh = self.build_mesh(ctx);
            canvas.draw(&mesh, offset_param(offset));
        }
        for (t, dp) in &self.texts {
            canvas.draw(t, offset_dp(dp, offset));
        }
        Ok(())
    }

    pub fn finish(self, ctx: &mut Context, canvas: &mut ggez::graphics::Canvas) -> GameResult {
        self.finish_at(ctx, canvas, [0.0, 0.0])
    }
}

/// DrawParam с нулевым dest, сдвинутым на off — для mesh из MeshBuilder.
pub fn offset_param(off: [f32; 2]) -> DrawParam {
    DrawParam::default().dest(off)
}

/// Копия DrawParam с dest, сдвинутым на off — для текстов.
/// Сохраняет прочие поля (scale, rotation, color, ...).
pub fn offset_dp(dp: &DrawParam, off: [f32; 2]) -> DrawParam {
    let mut d = *dp;
    match &mut d.transform {
        Transform::Values { dest, .. } => {
            dest.x += off[0];
            dest.y += off[1];
        }
        Transform::Matrix(_) => {
            // Матричный transform не поддерживает простое смещение dest.
            // В нашем случае (txt/txt_lt) transform всегда Values,
            // так что эта ветка не достигается.
        }
    }
    d
}
