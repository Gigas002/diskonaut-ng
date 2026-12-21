use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};

use super::{draw_filled_rect, draw_next_symbol, draw_rect};

fn rows(buf: &Buffer) -> Vec<String> {
    let area = buf.area;
    (0..area.height)
        .map(|y| (0..area.width).map(|x| buf[(x, y)].symbol()).collect())
        .collect()
}

#[test]
fn a_line_over_another_becomes_their_junction() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 1, 1));
    draw_next_symbol(&mut buf, 0, 0, "│");
    draw_next_symbol(&mut buf, 0, 0, "─");
    assert_eq!(buf[(0, 0)].symbol(), "┼");
}

#[test]
fn neighbouring_boxes_share_a_border() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 7, 3));
    draw_rect(&mut buf, (0, 0), (3, 2));
    draw_rect(&mut buf, (3, 0), (3, 2));
    assert_eq!(rows(&buf), ["┌──┬──┐", "│  │  │", "└──┴──┘"]);
}

#[test]
fn an_empty_box_draws_nothing() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 3, 3));
    draw_rect(&mut buf, (0, 0), (0, 2));
    assert_eq!(rows(&buf), ["   ", "   ", "   "]);
}

#[test]
fn a_filled_box_covers_what_was_there() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 4, 3));
    buf.set_string(0, 1, "abcd", Style::default());
    let style = Style::default().fg(Color::Red);
    draw_filled_rect(&mut buf, style, &Rect::new(0, 0, 3, 2));
    assert_eq!(rows(&buf), ["┌──┐", "│  │", "└──┘"]);
    assert_eq!(buf[(1, 1)].fg, Color::Red);
}
