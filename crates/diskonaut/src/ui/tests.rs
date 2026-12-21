use std::cell::RefCell;
use std::io;
use std::sync::mpsc;
use std::time::Duration;

use diskonaut_core::clock::{Clock, ManualClock};
use diskonaut_core::disk::{Disk, RealDisk};
use ratatui::crossterm::event::KeyCode;

use super::{Channel, Inbox, Msg, Ports, TICK, run};
use crate::screens::explorer::{ExplorerScreen, FLASH, Mode};
use crate::testing::{
    FakeDisk, ScriptedInbox, Step, char_key, draw, file, key, msg, scan_msgs, scanned, screen_with,
    terminal, text,
};
use crate::ui::input::Input;

/// Runs `screen` through `steps`; the frames drawn, as text, and the inbox's timeouts.
fn play(
    screen: &mut ExplorerScreen,
    steps: Vec<Step>,
    clock: &ManualClock,
    disk: &dyn Disk,
    log: &RefCell<Vec<String>>,
) -> (io::Result<()>, Vec<Duration>) {
    let mut inbox = ScriptedInbox::new(steps, clock);
    let mut term = terminal(80, 24);
    let result = run(
        screen,
        Ports {
            inbox: &mut inbox,
            clock,
            disk,
            draw: &mut |screen| {
                draw(&mut term, screen);
                log.borrow_mut().push(format!("draw {}", text(&term)));
                Ok(())
            },
        },
    );
    (result, inbox.timeouts)
}

fn draws(log: &RefCell<Vec<String>>) -> usize {
    log.borrow()
        .iter()
        .filter(|line| line.starts_with("draw"))
        .count()
}

#[test]
fn scanning_draws_at_once_then_every_tick() {
    let dir = tempfile::tempdir().unwrap();
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = screen_with(dir.path(), &Default::default());
    let (result, timeouts) = play(
        &mut screen,
        vec![Step::Wait, Step::Wait],
        &clock,
        &FakeDisk::default(),
        &log,
    );
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
    assert_eq!(timeouts, [TICK, TICK, TICK]);
    assert_eq!(draws(&log), 3);
    assert_eq!(screen.progress, 9);
}

#[test]
fn entries_wait_for_the_next_tick_to_show() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("a"), 4096);
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = screen_with(dir.path(), &Default::default());
    let mut steps = scan_msgs(dir.path());
    let entries = steps.len();
    steps.push(Step::Wait);
    let (_, timeouts) = play(&mut screen, steps, &clock, &FakeDisk::default(), &log);
    // One draw at the start, one at the tick: none per entry.
    assert_eq!(draws(&log), 2);
    assert_eq!(timeouts.len(), entries + 2);
    // Each entry came at time 0: the loop waits for what is left of the tick.
    assert!(timeouts.iter().all(|timeout| *timeout == TICK));
}

#[test]
fn once_scanned_it_waits_for_messages_only() {
    let dir = tempfile::tempdir().unwrap();
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = screen_with(dir.path(), &Default::default());
    let (_, timeouts) = play(
        &mut screen,
        vec![Step::Msg(Msg::ScanDone)],
        &clock,
        &FakeDisk::default(),
        &log,
    );
    assert!(screen.loaded);
    assert_eq!(draws(&log), 2);
    assert!(timeouts[1] > Duration::from_secs(60), "{timeouts:?}");
}

#[test]
fn keys_that_change_nothing_draw_nothing() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("a"), 4096);
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = scanned(dir.path(), 80, 24);
    let _ = play(
        &mut screen,
        vec![msg(&char_key('z')), msg(&char_key('z'))],
        &clock,
        &FakeDisk::default(),
        &log,
    );
    assert_eq!(draws(&log), 0);
}

#[test]
fn quitting_asks_and_ends_the_loop() {
    let dir = tempfile::tempdir().unwrap();
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = scanned(dir.path(), 80, 24);
    let steps = vec![
        msg(&char_key('q')),
        msg(&char_key('n')),
        msg(&char_key('q')),
        msg(&char_key('y')),
    ];
    let (result, _) = play(&mut screen, steps, &clock, &FakeDisk::default(), &log);
    result.unwrap();
    assert!(screen.should_quit());
    assert!(log.borrow()[0].contains("quit?"), "{}", log.borrow()[0]);
}

#[test]
fn deleting_is_drawn_before_the_disk_is_asked() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("big"), 100_000);
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let disk = FakeDisk {
        log: Some(&log),
        ..FakeDisk::default()
    };
    let mut screen = scanned(dir.path(), 80, 24);
    screen.board.set_selected_index(&0);
    let steps = vec![msg(&char_key('d')), msg(&char_key('y'))];
    let _ = play(&mut screen, steps, &clock, &disk, &log);
    let log = log.borrow();
    let removed = log
        .iter()
        .position(|line| line.starts_with("remove"))
        .unwrap();
    assert!(
        log[removed - 1].contains("Deleting"),
        "{}",
        log[removed - 1]
    );
    assert!(log[removed].ends_with("big"));
    assert!(!log[removed + 1].contains("Deleting"));
    assert_eq!(disk.removed.borrow().len(), 1);
}

#[test]
fn the_space_freed_flashes_for_a_moment() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("big"), 100_000);
    file(&dir.path().join("small"), 4096);
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = scanned(dir.path(), 80, 24);
    screen.board.set_selected_index(&0);
    let steps = vec![msg(&char_key('d')), msg(&char_key('y')), Step::Wait];
    let (_, timeouts) = play(&mut screen, steps, &clock, &FakeDisk::default(), &log);
    assert_eq!(timeouts[2], FLASH);
    assert_eq!(clock.now(), FLASH);
    assert_eq!(screen.flash_until, None);
    assert!(screen.file_tree.space_freed > 0);
    assert_eq!(draws(&log), 4, "the question, Deleting, the flash, its end");
}

#[test]
fn the_path_turns_red_for_a_moment_when_going_up_from_the_top() {
    let dir = tempfile::tempdir().unwrap();
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = scanned(dir.path(), 80, 24);
    let steps = vec![msg(&key(KeyCode::Esc)), Step::Wait];
    let (_, timeouts) = play(&mut screen, steps, &clock, &FakeDisk::default(), &log);
    assert_eq!(timeouts[1], FLASH);
    assert_eq!(screen.path_red_until, None);
    assert_eq!(draws(&log), 2);
}

#[test]
fn a_failed_deletion_shows_its_error() {
    let dir = tempfile::tempdir().unwrap();
    file(&dir.path().join("big"), 100_000);
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let disk = FakeDisk {
        fail: Some(io::ErrorKind::PermissionDenied),
        ..FakeDisk::default()
    };
    let mut screen = scanned(dir.path(), 80, 24);
    screen.board.set_selected_index(&0);
    let _ = play(
        &mut screen,
        vec![msg(&char_key('d')), msg(&char_key('y'))],
        &clock,
        &disk,
        &log,
    );
    assert!(matches!(&screen.mode, Mode::ErrorMessage(m) if m.contains("refused")));
    assert!(
        log.borrow()
            .last()
            .unwrap()
            .contains("refused by the fake disk")
    );
    assert_eq!(screen.file_tree.space_freed, 0);
}

#[test]
fn a_resize_closes_a_dialog_and_redraws() {
    let dir = tempfile::tempdir().unwrap();
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = scanned(dir.path(), 80, 24);
    let _ = play(
        &mut screen,
        vec![msg(&char_key('q')), Step::Msg(Msg::Input(Input::Resize))],
        &clock,
        &FakeDisk::default(),
        &log,
    );
    assert!(matches!(screen.mode, Mode::Normal));
    assert_eq!(draws(&log), 2);
}

#[test]
fn the_channel_times_out_and_ends_when_its_senders_are_gone() {
    let (sender, receiver) = mpsc::sync_channel(1);
    let mut channel = Channel(receiver);
    assert!(channel.next(Duration::ZERO).unwrap().is_none());
    sender.send(Msg::ScanDone).unwrap();
    assert!(matches!(
        channel.next(Duration::ZERO),
        Ok(Some(Msg::ScanDone))
    ));
    drop(sender);
    let error = channel.next(Duration::from_secs(1)).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::UnexpectedEof);
}

/// Keys through the loop, from the scan to quitting, on a real folder: delete is refused
/// while scanning, Enter goes into the largest folder, `d` `n` cancels, `d` `y` deletes,
/// Esc goes back, `q` `n` stays and `q` `y` quits.
#[test]
fn a_session_driven_by_keys() {
    let dir = tempfile::tempdir().unwrap();
    // `sub` is the largest tile, so it is the one entered.
    file(&dir.path().join("small"), 100_000);
    file(&dir.path().join("sub").join("inner"), 300_000);
    let clock = ManualClock::new();
    let log = RefCell::new(vec![]);
    let mut screen = screen_with(dir.path(), &Default::default());
    let mut steps = scan_msgs(dir.path());
    steps.push(Step::Wait);
    steps.extend(
        [char_key('l'), char_key('d'), char_key('x'), char_key('y')]
            .iter()
            .map(msg),
    );
    steps.push(Step::Msg(Msg::ScanDone));
    steps.extend(
        [
            key(KeyCode::Enter),
            char_key('l'),
            char_key('d'),
            char_key('n'),
            char_key('d'),
            char_key('y'),
            key(KeyCode::Esc),
            char_key('+'),
            char_key('-'),
            char_key('0'),
            char_key('j'),
            char_key('k'),
            char_key('h'),
            char_key('q'),
            char_key('n'),
            char_key('q'),
            char_key('y'),
        ]
        .iter()
        .map(msg),
    );
    let (result, _) = play(&mut screen, steps, &clock, &RealDisk, &log);
    result.unwrap();
    assert!(screen.should_quit());
    assert!(dir.path().join("small").exists());
    assert!(
        !dir.path().join("sub").join("inner").exists(),
        "d y deleted it"
    );
    assert!(dir.path().join("sub").exists());
    assert!(
        screen.file_tree.current_folder_names.is_empty(),
        "Esc went back"
    );
    assert!(screen.file_tree.space_freed >= 300_000);
}
