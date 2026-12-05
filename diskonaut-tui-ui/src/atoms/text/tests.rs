use ratatui::layout::Rect;

use super::{centered_x, width};

#[test]
fn width_counts_columns_not_bytes() {
    assert_eq!(width("abc"), 3);
    assert_eq!(width("é"), 1);
    assert_eq!(width("漢字"), 4);
}

#[test]
fn centred_rounding_up_and_left_aligned_when_too_wide() {
    let rect = Rect::new(10, 0, 9, 1);
    assert_eq!(centered_x(&rect, "abc"), 13);
    assert_eq!(centered_x(&rect, "abcd"), 13);
    assert_eq!(centered_x(&rect, "a much longer text"), 10);
}
