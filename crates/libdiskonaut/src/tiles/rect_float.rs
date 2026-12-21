use crate::tiles::Area;

#[derive(Clone, Debug)]
/// A rectangle in fractions of terminal cells, as the layout computes it.
pub struct RectFloat {
    /// Its left edge.
    pub x: f64,
    /// Its top edge.
    pub y: f64,
    /// Its width.
    pub width: f64,
    /// Its height.
    pub height: f64,
}

impl RectFloat {
    /// The same rectangle as `rect`.
    pub fn new(rect: &Area) -> Self {
        RectFloat {
            x: rect.x as f64,
            y: rect.y as f64,
            height: rect.height as f64,
            width: rect.width as f64,
        }
    }
    /// The rectangle in whole cells, its edges rounded so that neighbours still meet.
    pub fn round(&self) -> Area {
        let rounded_x = self.x.round();
        let rounded_y = self.y.round();
        let mut rect = Area {
            x: rounded_x as u16,
            y: rounded_y as u16,
            width: ((self.x - rounded_x) + self.width).round() as u16,
            height: ((self.y - rounded_y) + self.height).round() as u16,
        };

        // fix rounding errors
        if (self.x + self.width).round() as u16 > rect.x + rect.width {
            rect.width += 1;
        }
        if (self.y + self.height).round() as u16 > rect.y + rect.height {
            rect.height += 1;
        }
        rect
    }
}
