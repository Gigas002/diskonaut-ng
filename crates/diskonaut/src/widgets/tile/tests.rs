use std::ffi::OsString;

use diskonaut_core::tiles::{FileType, Tile};
use diskonaut_tui_ui::molecules::grid::Kind;

use super::cell;

fn tile(file_type: FileType, width: u16, height: u16) -> Tile {
    Tile {
        x: 3,
        y: 4,
        width,
        height,
        name: OsString::from("photos"),
        size: 2048,
        descendants: matches!(file_type, FileType::Folder).then_some(12),
        percentage: 0.5,
        file_type,
    }
}

#[test]
fn a_wide_folder_shows_its_entries_and_share() {
    let c = cell(&tile(FileType::Folder, 60, 5));
    assert_eq!((c.x, c.y, c.width, c.height), (3, 4, 60, 5));
    assert_eq!(c.kind, Kind::Folder);
    assert_eq!(c.first_line, "photos/ (+12 descendants)");
    assert!(c.second_line.contains("50%"), "{}", c.second_line);
}

#[test]
fn a_narrow_tile_shortens_its_lines() {
    let c = cell(&tile(FileType::Folder, 14, 5));
    assert_eq!(c.first_line, "photos/ (+12)");
    let c = cell(&tile(FileType::File, 6, 5));
    assert_eq!(c.kind, Kind::File);
    assert!(c.first_line.chars().count() <= 4, "{}", c.first_line);
}

#[test]
fn a_tile_too_small_for_text_gets_none_instead_of_panicking() {
    let c = cell(&tile(FileType::File, 1, 1));
    assert_eq!(c.second_line, "");
}
