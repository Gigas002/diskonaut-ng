use ratatui::style::{Color, Modifier};

use super::{dialog, tile, title};

#[test]
fn a_selected_file_is_magenta_on_grey() {
    let style = tile::file(true);
    assert_eq!(style.first_line.fg, Some(Color::Magenta));
    assert_eq!(style.first_line.bg, Some(Color::Gray));
    assert!(style.fill.is_some());
    assert_eq!(tile::file(false).fill, None);
}

#[test]
fn a_folder_is_blue_and_white_on_blue_when_selected() {
    assert_eq!(tile::folder(true).first_line.fg, Some(Color::White));
    assert_eq!(tile::folder(true).first_line.bg, Some(Color::Blue));
    assert_eq!(tile::folder(false).first_line.fg, Some(Color::Blue));
    assert!(
        tile::folder(false)
            .first_line
            .add_modifier
            .contains(Modifier::BOLD)
    );
}

#[test]
fn dialogs_are_bold_on_black_in_their_tone() {
    for (style, color) in [
        (dialog::danger(), Color::Red),
        (dialog::neutral(), Color::White),
        (dialog::warning(), Color::Yellow),
    ] {
        assert_eq!((style.fg, style.bg), (Some(color), Some(Color::Black)));
        assert!(style.add_modifier.contains(Modifier::BOLD));
    }
}

#[test]
fn the_title_is_bold_only_once_scanned() {
    assert!(title::base(true).add_modifier.contains(Modifier::BOLD));
    assert!(!title::base(false).add_modifier.contains(Modifier::BOLD));
    assert_eq!(title::alert(title::base(true)).fg, Some(Color::Red));
}
