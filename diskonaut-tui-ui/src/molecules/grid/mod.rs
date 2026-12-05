//! The grid: boxes that share their borders, each with a name and a size centred in it;
//! the selected one filled; the corner of entries too small to draw, filled with `x`.

use ::ratatui::buffer::Buffer;
use ::ratatui::layout::Rect;
use ::ratatui::widgets::Widget;
use ::unicode_width::UnicodeWidthStr;

use crate::atoms::lines::draw_rect;
use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// What a box holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A file.
    File,
    /// A folder.
    Folder,
}

/// One box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Its left column.
    pub x: u16,
    /// Its top row.
    pub y: u16,
    /// Its width.
    pub width: u16,
    /// Its height.
    pub height: u16,
    /// The name, already fitted to the box.
    pub first_line: String,
    /// The size, already fitted to the box.
    pub second_line: String,
    /// What it holds.
    pub kind: Kind,
}

/// The boxes, which is selected, and where the small entries start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<'a> {
    /// The boxes.
    pub cells: &'a [Cell],
    /// The selected box.
    pub selected: Option<usize>,
    /// Where the corner of small entries starts: everything right of and below it.
    pub small_files: Option<(u16, u16)>,
}

fn draw_small_files(buf: &mut Buffer, rect: Rect) {
    for x in rect.x + 1..(rect.x + rect.width) {
        for y in rect.y + 1..(rect.y + rect.height) {
            let cell = &mut buf[(x, y)];
            cell.set_symbol("x");
            cell.set_style(theme::small_files());
        }
    }
    draw_rect(buf, (rect.x, rect.y), (rect.width, rect.height));
}

fn draw_empty_folder(buf: &mut Buffer, area: Rect) {
    for x in area.x + 1..area.x + area.width {
        for y in area.y + 1..area.y + area.height {
            let cell = &mut buf[(x, y)];
            cell.set_symbol("█");
            cell.set_style(theme::small_files());
        }
    }
    let empty_folder_line = "Folder is empty";
    let text_length = empty_folder_line.len();
    let text_start_position =
        ((area.width - text_length as u16) as f64 / 2.0).ceil() as u16 + area.x;
    buf.set_string(
        text_start_position,
        (area.height / 2) + area.y - 1,
        empty_folder_line,
        ratatui::style::Style::default(),
    );
    draw_rect(buf, (area.x, area.y), (area.width, area.height));
}

fn draw_cell_text(buf: &mut Buffer, tile: &Cell, selected: bool) {
    let first_line = &tile.first_line;
    let first_line_length = first_line.width() as u16;
    let first_line_start_position =
        ((tile.width - first_line_length) as f64 / 2.0).ceil() as u16 + tile.x;
    let second_line = &tile.second_line;
    let second_line_length = second_line.width();
    let second_line_start_position =
        ((tile.width - second_line_length as u16) as f64 / 2.0).ceil() as u16 + tile.x;

    let style = match tile.kind {
        Kind::File => theme::tile::file(selected),
        Kind::Folder => theme::tile::folder(selected),
    };
    let (first_line_style, second_line_style) = (style.first_line, style.second_line);

    if let Some(background_style) = style.fill {
        for x in tile.x + 1..tile.x + tile.width {
            for y in tile.y + 1..tile.y + tile.height {
                // Both the symbol and the style: some terminals don't show the colors,
                // and the symbol alone still marks the selection.
                buf[(x, y)].set_symbol("█").set_style(background_style);
            }
        }
    }

    // Where the two lines go, by the box's height.
    let (first_y, second_y) = if tile.height > 5 {
        let line_gap = if tile.height.is_multiple_of(2) { 1 } else { 2 };
        (
            (tile.height / 2) + tile.y - 1,
            Some((tile.height / 2) + tile.y + line_gap),
        )
    } else if tile.height == 5 {
        (
            (tile.height / 2) + tile.y,
            Some((tile.height / 2) + tile.y + 1),
        )
    } else if tile.height == 4 {
        (tile.y + 1, Some(tile.y + 3))
    } else if tile.height > 2 {
        (tile.y + 1, Some(tile.y + 2))
    } else {
        (tile.y + 1, None)
    };
    buf.set_string(
        first_line_start_position,
        first_y,
        first_line,
        first_line_style,
    );
    if let Some(second_y) = second_y {
        buf.set_string(
            second_line_start_position,
            second_y,
            second_line,
            second_line_style,
        );
    }
}

impl Widget for Grid<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if self.cells.is_empty() {
            draw_empty_folder(buf, area);
        } else {
            for (index, cell) in self.cells.iter().enumerate() {
                draw_cell_text(buf, cell, self.selected == Some(index));
                draw_rect(buf, (cell.x, cell.y), (cell.width, cell.height));
            }
        }
        if let Some((x, y)) = self.small_files {
            let small_files_rect = Rect {
                x,
                y,
                width: (area.x + area.width) - x,
                height: (area.y + area.height) - y,
            };
            draw_small_files(buf, small_files_rect);
        }
    }
}
