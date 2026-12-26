// src/gui/layout.rs
use ggez::graphics::Rect;

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Layout {
    pub ox: f32, // верхний левый угол сетки (grid) вписанной в область
    pub oy: f32,
    pub tile: f32, // размер ячейки сетки
    pub rows: usize,
    pub cols: usize,
    pub area: Rect, // область, в которой рисуется сетка
}

impl Layout {
    pub const MAX_TILE: f32 = 88.0;

    pub fn recalculate(
        &mut self,
        area: Rect,
        cols: usize,
        rows: usize,
        zoom: f32,
        labels: bool,
    ) -> Self {
        let cf = cols.max(1) as f32;
        let rf = rows.max(1) as f32;
        let pad = if labels { 34.0 } else { 20.0 };
        let aw = (area.w - pad * 2.0).max(8.0);
        let ah = (area.h - pad * 2.0).max(8.0);
        let base = (aw / cols as f32).min(ah / rows as f32).min(Self::MAX_TILE);
        self.tile = (base * zoom).max(4.0);
        self.ox = area.x + (area.w - self.tile * cf) / 2.0;
        self.oy = area.y + (area.h - self.tile * rf) / 2.0;
        self.rows = rows;
        self.cols = cols;
        self.area = area;
    }

    // координаты левого верхнего угла ячейки
    pub fn cell(&self, col: f32, row: f32) -> (f32, f32) {
        (self.ox + col * self.tile, self.oy + row * self.tile)
    }

    // центр ячейки
    pub fn cell_center(&self, col: f32, row: f32) -> (f32, f32) {
        (
            self.ox + self.tile * (col + 0.5),
            self.oy + self.tile * (row + 0.5),
        )
    }

    // прямоугольник всей сетки
    pub fn area_grid(&self) -> Rect {
        Rect::new(
            self.ox,
            self.oy,
            self.tile * self.cols as f32,
            self.tile * self.rows as f32,
        )
    }
}
