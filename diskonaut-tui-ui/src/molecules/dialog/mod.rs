//! A dialog: a filled box in the middle of the screen, with lines of text centred in it at
//! given distances from its middle row.

use ::ratatui::buffer::Buffer;
use ::ratatui::layout::Rect;
use ::ratatui::style::Style;
use ::ratatui::widgets::Widget;

use crate::atoms::lines::draw_filled_rect;
use crate::atoms::text::centered_x;

#[cfg(test)]
mod tests;

/// Where a dialog goes on `screen`: 10 rows, half the width (at most 150 columns), in the
/// middle.
pub fn area(screen: Rect) -> Rect {
    let (width, height) = if screen.width > 150 {
        (150, 10)
    } else {
        (screen.width / 2, 10)
    };
    Rect {
        x: ((screen.x + screen.width) / 2) - width / 2,
        y: ((screen.y + screen.height) / 2).saturating_sub(height / 2),
        width,
        height,
    }
}

/// The room for text inside a dialog of `area`: its width less two columns each side.
pub fn text_width(area: Rect) -> u16 {
    area.width.saturating_sub(4)
}

/// A line of a dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Rows below the dialog's middle row (above when negative).
    pub row: i16,
    /// The text, already fitted to the dialog.
    pub text: String,
}

/// A dialog: its style (box and text) and its lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    /// The box's and the text's style.
    pub style: Style,
    /// The lines.
    pub lines: Vec<Line>,
}

impl Widget for Dialog {
    /// Draws the dialog in the middle of `screen`, over what is there.
    fn render(self, screen: Rect, buf: &mut Buffer) {
        let rect = area(screen);
        draw_filled_rect(buf, self.style, &rect);
        let middle = i32::from(rect.y + rect.height / 2);
        for line in self.lines {
            let Ok(y) = u16::try_from(middle + i32::from(line.row)) else {
                continue;
            };
            buf.set_string(centered_x(&rect, &line.text), y, &line.text, self.style);
        }
    }
}
