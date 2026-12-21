use std::ffi::{OsStr, OsString};
use std::fs;
use std::time::Duration;

use diskonaut_core::FileToDelete;
use diskonaut_core::disk::{Disk, RealDisk};
use diskonaut_core::tiles::FileType;
use ratatui::crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;

use super::{ExplorerScreen, FLASH, Mode};
use crate::testing::{actions, char_key, file, key, scanned, screen_with};
use crate::ui::input::Actions;

const NOW: Duration = Duration::from_secs(7);

fn press(screen: &mut ExplorerScreen, event: Event) {
    screen.key(actions(&event), NOW);
}

#[test]
fn fitting_below_the_minimum_size_shows_the_too_small_message() {
    let dir = tempfile::tempdir().unwrap();
    let mut screen = scanned(dir.path(), 80, 24);
    screen.fit(Rect::new(0, 0, 49, 24));
    assert!(matches!(screen.mode, Mode::ScreenTooSmall));
    let mut screen = scanned(dir.path(), 80, 24);
    screen.fit(Rect::new(0, 0, 50, 14));
    assert!(matches!(screen.mode, Mode::ScreenTooSmall));
    let mut screen = scanned(dir.path(), 80, 24);
    screen.fit(Rect::new(0, 0, 50, 15));
    assert!(matches!(screen.mode, Mode::Normal));
}

#[test]
fn the_too_small_message_answers_only_quit() {
    let dir = tempfile::tempdir().unwrap();
    let mut screen = scanned(dir.path(), 40, 10);
    press(&mut screen, char_key('d'));
    assert!(!screen.should_quit() && !screen.take_dirty());
    press(
        &mut screen,
        Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
    );
    assert!(screen.should_quit());
}

#[test]
fn a_resize_leaves_the_too_small_message_to_be_checked_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut screen = scanned(dir.path(), 40, 10);
    screen.resize();
    assert!(matches!(screen.mode, Mode::Normal));
    assert!(screen.take_dirty());
}

#[test]
fn each_loading_tick_steps_the_animation_by_three() {
    let dir = tempfile::tempdir().unwrap();
    let mut screen = screen_with(dir.path(), &Default::default());
    screen.loading_tick();
    screen.loading_tick();
    assert_eq!(screen.progress, 6);
    assert!(screen.take_dirty());
}

#[test]
fn enter_goes_into_the_largest_folder_when_nothing_is_selected() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("sub").join("large.dat"), 8192);
    file(&dir.path().join("tiny.txt"), 1);
    let mut screen = scanned(dir.path(), 80, 24);
    press(&mut screen, key(KeyCode::Enter));
    assert_eq!(screen.file_tree.get_current_path(), dir.path().join("sub"));
    assert_eq!(
        screen.file_tree.current_folder_names,
        [OsString::from("sub")]
    );
    assert!(screen.take_dirty());
}

#[test]
fn delete_asks_first_once_scanned() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("remove_me.txt");
    file(&target, 10);
    let mut screen = scanned(dir.path(), 80, 24);
    let index = screen
        .board
        .tiles
        .iter()
        .position(|tile| tile.name == OsStr::new("remove_me.txt"))
        .unwrap();
    screen.board.set_selected_index(&index);
    press(&mut screen, char_key('d'));
    assert!(matches!(&screen.mode, Mode::DeleteFile(f) if f.full_path() == target));
    assert!(
        screen.take_pending_delete().is_none(),
        "nothing deleted before yes"
    );
    press(&mut screen, char_key('y'));
    assert!(screen.deleting);
    assert_eq!(screen.take_pending_delete().unwrap().full_path(), target);
    assert!(screen.take_pending_delete().is_none(), "asked once");
    assert!(target.exists(), "the screen deletes nothing itself");
}

#[test]
fn no_answers_the_delete_question() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("a"), 10);
    let mut screen = scanned(dir.path(), 80, 24);
    screen.board.set_selected_index(&0);
    press(&mut screen, char_key('d'));
    press(&mut screen, char_key('n'));
    assert!(matches!(screen.mode, Mode::Normal));
    assert!(screen.take_pending_delete().is_none());
}

#[test]
fn delete_without_a_selection_does_nothing() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("a"), 10);
    let mut screen = scanned(dir.path(), 80, 24);
    press(&mut screen, char_key('d'));
    assert!(matches!(screen.mode, Mode::Normal));
    assert!(!screen.take_dirty());
}

#[test]
fn delete_while_scanning_warns_and_any_event_closes_the_warning() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("a"), 10);
    let mut screen = scanned(dir.path(), 80, 24);
    screen.mode = Mode::Loading;
    screen.loaded = false;
    screen.board.set_selected_index(&0);
    press(&mut screen, char_key('d'));
    assert!(matches!(screen.mode, Mode::WarningMessage));
    screen.take_dirty();
    // A mouse move or focus change counts too; the warning stays until the next drawing.
    screen.key(Actions::default(), NOW);
    assert!(matches!(screen.mode, Mode::Loading));
    assert!(!screen.take_dirty());
}

#[test]
fn quit_asks_and_remembers_whether_the_scan_had_finished() {
    let dir = tempfile::tempdir().unwrap();
    let mut screen = screen_with(dir.path(), &Default::default());
    press(&mut screen, char_key('q'));
    assert!(matches!(screen.mode, Mode::Exiting { app_loaded: false }));
    press(&mut screen, key(KeyCode::Esc));
    assert!(matches!(screen.mode, Mode::Loading));
    let mut screen = scanned(dir.path(), 80, 24);
    press(&mut screen, char_key('q'));
    assert!(matches!(screen.mode, Mode::Exiting { app_loaded: true }));
    press(&mut screen, char_key('y'));
    assert!(screen.should_quit());
}

#[test]
fn an_error_is_dismissed_by_the_parent_key_or_quit() {
    let dir = tempfile::tempdir().unwrap();
    for event in [key(KeyCode::Esc), char_key('q')] {
        let mut screen = scanned(dir.path(), 80, 24);
        screen.mode = Mode::ErrorMessage("oops".into());
        press(&mut screen, char_key('y'));
        assert!(matches!(screen.mode, Mode::ErrorMessage(_)));
        press(&mut screen, event);
        assert!(matches!(screen.mode, Mode::Normal));
        assert!(!screen.should_quit());
    }
}

#[test]
fn going_up_from_the_top_turns_the_path_red_until_the_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let mut screen = scanned(dir.path(), 80, 24);
    press(&mut screen, key(KeyCode::Esc));
    assert_eq!(screen.path_red_until, Some(NOW + FLASH));
    assert_eq!(screen.next_deadline(), Some(NOW + FLASH));
    screen.take_dirty();
    screen.expire(NOW + FLASH - Duration::from_millis(1));
    assert!(screen.path_red_until.is_some() && !screen.take_dirty());
    screen.expire(NOW + FLASH);
    assert!(screen.path_red_until.is_none() && screen.take_dirty());
    assert_eq!(screen.next_deadline(), None);
}

#[test]
fn the_next_deadline_is_the_earliest() {
    let dir = tempfile::tempdir().unwrap();
    let mut screen = scanned(dir.path(), 80, 24);
    screen.path_red_until = Some(Duration::from_secs(9));
    screen.flash_until = Some(Duration::from_secs(8));
    assert_eq!(screen.next_deadline(), Some(Duration::from_secs(8)));
}

/// Deleting a symlink removes the link, never what it points to, and works for a link whose
/// target is gone: that one used to fail with "No such file or directory", because the type
/// was read through the link.
#[test]
fn deleting_a_symlink_removes_only_the_link() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("precious"), b"keep me").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("to_folder")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("precious"), dir.path().join("to_file"))
        .unwrap();
    std::os::unix::fs::symlink(dir.path().join("gone"), dir.path().join("dangling")).unwrap();

    let mut screen = scanned(dir.path(), 80, 24);
    for name in ["to_folder", "to_file", "dangling"] {
        let file_to_delete = FileToDelete {
            path_in_filesystem: dir.path().to_path_buf(),
            path_to_file: vec![OsString::from(name)],
            file_type: FileType::File,
            num_descendants: None,
            size: 0,
        };
        let result = RealDisk.remove(&file_to_delete.full_path());
        screen.deleted(&file_to_delete, result, NOW);
        assert!(
            matches!(screen.mode, Mode::Normal),
            "{name}: {:?}",
            screen.mode
        );
        assert!(
            fs::symlink_metadata(dir.path().join(name)).is_err(),
            "{name} is gone"
        );
    }
    assert_eq!(
        fs::read(outside.path().join("precious")).unwrap(),
        b"keep me"
    );
}

#[test]
fn a_deletion_frees_its_space_and_flashes_it() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("a"), 100_000);
    file(&dir.path().join("b"), 10);
    let mut screen = scanned(dir.path(), 80, 24);
    screen.board.set_selected_index(&0);
    let file_to_delete = screen.file_to_delete().unwrap();
    screen.deleting = true;
    screen.deleted(&file_to_delete, Ok(()), NOW);
    assert!(!screen.deleting);
    assert_eq!(screen.file_tree.space_freed, file_to_delete.size);
    assert_eq!(screen.board.tiles.len(), 1);
    assert_eq!(screen.board.selected_index, None);
    assert_eq!(screen.flash_until, Some(NOW + FLASH));
}
