use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::Widget;

use super::TermTooSmall;

fn shown(width: u16) -> String {
    let mut buf = Buffer::empty(Rect::new(0, 0, width, 3));
    TermTooSmall::new().render(buf.area, &mut buf);
    (0..width).map(|x| buf[(x, 1)].symbol()).collect::<String>()
}

#[test]
fn the_longest_message_that_fits_on_the_middle_row() {
    assert!(shown(60).contains("Terminal window is too small"));
    assert!(shown(30).contains("Window too small"));
    assert!(
        shown(12).contains("¯\\_(ツ"),
        "a wide character takes two cells"
    );
    assert_eq!(shown(3).trim(), "!!!");
}
