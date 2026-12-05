use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use ratatui::widgets::Widget;

use super::{Cell, Grid, Kind};

fn cell(x: u16, width: u16, height: u16, kind: Kind) -> Cell {
    Cell {
        x,
        y: 0,
        width,
        height,
        first_line: "docs/".into(),
        second_line: "2.0K".into(),
        kind,
    }
}

fn rows(buf: &Buffer) -> Vec<String> {
    let area = buf.area;
    (0..area.height)
        .map(|y| (0..area.width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn boxes_with_their_text_centred() {
    let cells = [cell(0, 10, 4, Kind::Folder), cell(10, 8, 4, Kind::File)];
    let mut buf = Buffer::empty(Rect::new(0, 0, 19, 5));
    Grid {
        cells: &cells,
        selected: None,
        small_files: None,
    }
    .render(buf.area, &mut buf);
    let rows = rows(&buf);
    assert_eq!(rows[0], "┌─────────┬───────┐");
    assert_eq!(rows[1], "│  docs/  │ docs/ │");
    assert_eq!(rows[3], "│  2.0K   │ 2.0K  │");
    assert_eq!(buf[(3, 1)].fg, Color::Blue, "a folder's name is blue");
}

#[test]
fn the_selected_box_is_filled() {
    let cells = [cell(0, 10, 4, Kind::Folder)];
    let mut buf = Buffer::empty(Rect::new(0, 0, 11, 5));
    Grid {
        cells: &cells,
        selected: Some(0),
        small_files: None,
    }
    .render(buf.area, &mut buf);
    assert_eq!(buf[(1, 2)].symbol(), "█");
    assert_eq!(buf[(1, 2)].bg, Color::Blue);
}

#[test]
fn an_empty_folder_says_so() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 21, 7));
    Grid {
        cells: &[],
        selected: None,
        small_files: None,
    }
    .render(Rect::new(0, 0, 20, 6), &mut buf);
    assert!(rows(&buf)[2].contains("Folder is empty"));
}

#[test]
fn the_small_files_corner_is_filled_with_x() {
    let cells = [cell(0, 10, 4, Kind::File)];
    let mut buf = Buffer::empty(Rect::new(0, 0, 15, 5));
    Grid {
        cells: &cells,
        selected: None,
        small_files: Some((10, 0)),
    }
    .render(Rect::new(0, 0, 14, 4), &mut buf);
    assert_eq!(rows(&buf)[1], "│  docs/  │xxx│");
}
