use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::Widget;

use super::{Dialog, Line, area, text_width};

#[test]
fn half_the_screen_at_most_150_columns_ten_rows_in_the_middle() {
    assert_eq!(area(Rect::new(0, 0, 100, 30)), Rect::new(25, 10, 50, 10));
    assert_eq!(area(Rect::new(0, 0, 400, 40)), Rect::new(125, 15, 150, 10));
    assert_eq!(text_width(Rect::new(0, 0, 50, 10)), 46);
}

#[test]
fn a_narrow_screen_still_gets_a_dialog_instead_of_a_panic() {
    assert_eq!(area(Rect::new(0, 0, 20, 12)).width, 10);
}

#[test]
fn lines_centred_at_their_rows() {
    let screen = Rect::new(0, 0, 60, 20);
    let mut buf = Buffer::empty(screen);
    Dialog {
        style: Style::default().fg(Color::Red),
        lines: vec![
            Line {
                row: -2,
                text: "Quit?".into(),
            },
            Line {
                row: 3,
                text: "(y/n)".into(),
            },
        ],
    }
    .render(screen, &mut buf);
    let row = |y: u16| (0..60).map(|x| buf[(x, y)].symbol()).collect::<String>();
    let dialog = area(screen);
    let middle = dialog.y + dialog.height / 2;
    assert!(row(middle - 2).contains("Quit?"), "{}", row(middle - 2));
    assert!(row(middle + 3).contains("(y/n)"));
    assert_eq!(buf[(dialog.x, dialog.y)].symbol(), "┌");
    assert_eq!(buf[(dialog.x + 1, dialog.y + 1)].fg, Color::Red);
}
