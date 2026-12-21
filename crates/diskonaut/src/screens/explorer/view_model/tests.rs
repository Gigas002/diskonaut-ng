use std::time::Duration;

use ratatui::layout::Rect;

use super::{ExplorerVm, MainVm, build};
use crate::screens::explorer::{ExplorerScreen, Mode};
use crate::testing::{file, scanned};

const AREA: Rect = Rect::new(0, 0, 80, 24);

fn screen_in(mode: Mode) -> (tempfile::TempDir, ExplorerScreen) {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("a"), 100_000);
    file(&dir.path().join("b"), 50_000);
    let mut screen = scanned(dir.path(), 80, 24);
    screen.board.set_selected_index(&0);
    screen.progress = 12;
    screen.last_read_path = Some(dir.path().join("b"));
    screen.path_red_until = Some(Duration::from_secs(1));
    screen.flash_until = Some(Duration::from_secs(1));
    screen.board.zoom_level = 1;
    screen.loaded = !matches!(
        mode,
        Mode::Loading | Mode::WarningMessage | Mode::Exiting { app_loaded: false }
    );
    screen.mode = mode;
    (dir, screen)
}

fn main(mode: Mode) -> MainVm {
    let (_dir, screen) = screen_in(mode);
    match build(&screen, AREA) {
        ExplorerVm::Main(main) => *main,
        ExplorerVm::TooSmall => panic!("too small"),
    }
}

#[test]
fn scanning_shows_the_animation_and_the_last_path_read_and_hides_delete() {
    let vm = main(Mode::Loading);
    assert_eq!(vm.title.loading, Some(12));
    assert!(vm.title.path_error && !vm.title.flash);
    assert_eq!(vm.title.zoom, 1);
    assert!(vm.bottom.last_read_path.is_some() && vm.bottom.hide_delete);
    assert!(vm.dialog.is_none());
}

#[test]
fn once_scanned_the_space_freed_flashes() {
    let vm = main(Mode::Normal);
    assert_eq!(vm.title.loading, None);
    assert!(vm.title.flash && vm.title.path_error);
    assert!(vm.bottom.last_read_path.is_none() && !vm.bottom.hide_delete);
    assert!(vm.bottom.selected.is_some());
    assert_eq!(vm.cells.len(), 2);
    assert_eq!(vm.selected, Some(0));
}

#[test]
fn asking_to_delete_does_not_flash() {
    let (_dir, mut screen) = screen_in(Mode::Normal);
    screen.mode = Mode::DeleteFile(screen.file_to_delete().unwrap());
    let ExplorerVm::Main(vm) = build(&screen, AREA) else {
        panic!()
    };
    assert!(!vm.title.flash);
    assert!(vm.dialog.is_some());
}

#[test]
fn the_warning_shows_the_scan_without_the_zoom() {
    let vm = main(Mode::WarningMessage);
    assert_eq!(vm.title.loading, Some(12));
    assert_eq!(vm.title.zoom, 0);
    assert!(vm.bottom.hide_delete && vm.dialog.is_some());
}

#[test]
fn the_quit_dialog_shows_what_was_under_it() {
    assert_eq!(
        main(Mode::Exiting { app_loaded: false }).title.loading,
        Some(12)
    );
    let loaded = main(Mode::Exiting { app_loaded: true });
    assert_eq!(loaded.title.loading, None);
    assert!(loaded.title.flash && loaded.dialog.is_some());
}

#[test]
fn an_error_shows_over_the_scanned_screen() {
    let vm = main(Mode::ErrorMessage("oops".into()));
    assert_eq!(vm.title.loading, None);
    assert!(vm.title.flash);
    assert!(vm.dialog.unwrap().lines[0].text.contains("oops"));
}

#[test]
fn too_small_shows_only_the_message() {
    let (_dir, screen) = screen_in(Mode::ScreenTooSmall);
    assert!(matches!(build(&screen, AREA), ExplorerVm::TooSmall));
}
