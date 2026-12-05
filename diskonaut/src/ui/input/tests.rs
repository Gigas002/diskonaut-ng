use ratatui::crossterm::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind,
};

use super::{Actions, Input, actions, input, needs_quit_delay};
use crate::config::{KeyBinding, Keybinds};

fn key(code: KeyCode, modifiers: KeyModifiers) -> Event {
    Event::Key(KeyEvent::new(code, modifiers))
}

fn plain(c: char) -> Event {
    key(KeyCode::Char(c), KeyModifiers::NONE)
}

#[test]
fn keys_match_their_actions_and_the_built_in_alternatives() {
    let kb = Keybinds::default();
    assert!(actions(&plain('q'), &kb).quit);
    assert!(actions(&key(KeyCode::Char('c'), KeyModifiers::CONTROL), &kb).quit);
    assert!(actions(&plain('l'), &kb).right);
    assert!(actions(&key(KeyCode::Right, KeyModifiers::NONE), &kb).right);
    assert!(actions(&key(KeyCode::Char('f'), KeyModifiers::CONTROL), &kb).right);
    assert!(actions(&key(KeyCode::Char('n'), KeyModifiers::CONTROL), &kb).down);
    assert!(actions(&key(KeyCode::Char('+'), KeyModifiers::SHIFT), &kb).zoom_in);
    assert!(actions(&plain('\n'), &kb).enter);
}

#[test]
fn one_key_can_match_several_actions() {
    let esc = actions(&key(KeyCode::Esc, KeyModifiers::NONE), &Keybinds::default());
    assert!(esc.parent && esc.cancel);
    assert!(!esc.quit);
}

#[test]
fn configured_keys_replace_the_defaults() {
    let kb = Keybinds {
        delete: KeyBinding::char('x'),
        ..Keybinds::default()
    };
    assert!(actions(&plain('x'), &kb).delete);
    assert!(!actions(&plain('d'), &kb).delete);
}

#[test]
fn other_events_match_nothing_but_still_count() {
    let mouse = Event::Mouse(MouseEvent {
        kind: MouseEventKind::Moved,
        column: 0,
        row: 0,
        modifiers: KeyModifiers::NONE,
    });
    assert_eq!(
        input(&mouse, &Keybinds::default()),
        Input::Event(Actions::default())
    );
    assert_eq!(
        input(&Event::Resize(1, 1), &Keybinds::default()),
        Input::Resize
    );
}

#[test]
fn the_reader_pauses_after_quit_and_yes_only() {
    let kb = Keybinds::default();
    assert!(needs_quit_delay(&plain('q'), &kb));
    assert!(needs_quit_delay(&plain('y'), &kb));
    assert!(!needs_quit_delay(&plain('j'), &kb));
    assert!(!needs_quit_delay(&Event::FocusGained, &kb));
}
