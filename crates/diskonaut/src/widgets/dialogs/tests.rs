use std::ffi::OsString;
use std::path::PathBuf;

use diskonaut_core::FileToDelete;
use diskonaut_core::tiles::FileType;
use ratatui::layout::Rect;

use super::{confirm_quit, delete, error, scanning_warning};
use crate::config::Keybinds;
use crate::widgets::hints::KeyHints;

const WIDE: Rect = Rect::new(0, 0, 200, 50);
const NARROW: Rect = Rect::new(0, 0, 50, 15);

fn texts(dialog: &diskonaut_tui_ui::molecules::dialog::Dialog) -> Vec<(i16, String)> {
    dialog
        .lines
        .iter()
        .map(|line| (line.row, line.text.clone()))
        .collect()
}

fn folder() -> FileToDelete {
    FileToDelete {
        path_in_filesystem: PathBuf::from("/data"),
        path_to_file: vec![OsString::from("photos"), OsString::from("2026")],
        file_type: FileType::Folder,
        num_descendants: Some(31),
        size: 4096,
    }
}

#[test]
fn the_quit_question_shortens_to_fit() {
    let hints = KeyHints::new(&Keybinds::default());
    assert_eq!(
        texts(&confirm_quit(&hints, WIDE)),
        [
            (-2, "Are you sure you want to quit?".into()),
            (3, "(y/n)".into())
        ]
    );
    assert_eq!(texts(&confirm_quit(&hints, NARROW))[0].1, "Really quit?");
}

#[test]
fn the_delete_question_names_the_entry_and_how_many_it_holds() {
    let hints = KeyHints::new(&Keybinds::default());
    assert_eq!(
        texts(&delete(&folder(), false, &hints, WIDE)),
        [
            (-3, "Delete folder with 31 children?".into()),
            (0, "/data/photos/2026".into()),
            (3, "(y/n)".into())
        ]
    );
}

#[test]
fn while_deleting_the_dialog_says_so() {
    let hints = KeyHints::new(&Keybinds::default());
    assert_eq!(
        texts(&delete(&folder(), true, &hints, WIDE)),
        [(-1, "Deleting".into()), (1, "/data/photos/2026".into())]
    );
}

#[test]
fn an_error_is_cut_at_the_end_and_says_how_to_dismiss_it() {
    let hints = KeyHints::new(&Keybinds::default());
    let lines = texts(&error(&"x".repeat(300), &hints, NARROW));
    assert!(lines[0].1.chars().count() <= 21, "{lines:?}");
    assert_eq!(lines[1], (2, "(<ESC> to dismiss)".into()));
}

#[test]
fn the_scanning_warning_fits_a_narrow_screen() {
    let lines = texts(&scanning_warning(NARROW));
    assert_eq!(lines[0].1, "Can't delete now");
    assert_eq!(lines[1].1, "(any key to dismiss)");
}
