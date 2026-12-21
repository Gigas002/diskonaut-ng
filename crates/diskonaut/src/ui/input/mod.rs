//! Terminal events into what the explorer reads: the [`Actions`] an event matches under the
//! configured keys, or a resize.
//!
//! Every event that is not a resize counts, a mouse move or a key with no action included:
//! any of them closes the scanning warning.

use ratatui::crossterm::event::Event;

use crate::config::Keybinds;

#[cfg(test)]
mod tests;

/// The actions an event matches; one key may match several (`Esc` is both "parent" and
/// "cancel"), and each mode picks by its own order.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Actions {
    /// Quit (the quit key, or Ctrl-C).
    pub quit: bool,
    /// No (the cancel key, or the parent key).
    pub cancel: bool,
    /// Yes.
    pub confirm: bool,
    /// Delete the selected entry.
    pub delete: bool,
    /// Move left (the key, the arrow, or Ctrl-B).
    pub left: bool,
    /// Move right (the key, the arrow, or Ctrl-F).
    pub right: bool,
    /// Move up (the key, the arrow, or Ctrl-P).
    pub up: bool,
    /// Move down (the key, the arrow, or Ctrl-N).
    pub down: bool,
    /// Zoom in (the key, or Shift-+).
    pub zoom_in: bool,
    /// Zoom out.
    pub zoom_out: bool,
    /// Show everything again.
    pub reset_zoom: bool,
    /// Enter the selected folder (the key, or a newline).
    pub enter: bool,
    /// Go up a folder; dismiss an error.
    pub parent: bool,
}

/// What happened at the terminal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    /// An event other than a resize, and the actions it matches.
    Event(Actions),
    /// The terminal changed size.
    Resize,
}

/// The actions `evt` matches under `keybinds`.
pub fn actions(evt: &Event, keybinds: &Keybinds) -> Actions {
    Actions {
        quit: keybinds.is_quit(evt),
        cancel: keybinds.is_cancel(evt),
        confirm: keybinds.is_confirm(evt),
        delete: keybinds.delete.matches_event(evt),
        left: keybinds.is_move_left(evt),
        right: keybinds.is_move_right(evt),
        up: keybinds.is_move_up(evt),
        down: keybinds.is_move_down(evt),
        zoom_in: keybinds.is_zoom_in(evt),
        zoom_out: keybinds.zoom_out.matches_event(evt),
        reset_zoom: keybinds.reset_zoom.matches_event(evt),
        enter: keybinds.is_enter(evt),
        parent: keybinds.parent.matches_event(evt),
    }
}

/// What `evt` means under `keybinds`.
pub fn input(evt: &Event, keybinds: &Keybinds) -> Input {
    match evt {
        Event::Resize(..) => Input::Resize,
        evt => Input::Event(actions(evt, keybinds)),
    }
}

/// Whether the key reader should pause after `evt`: a key that may end the program (quit,
/// or yes), so it doesn't read a key meant for the shell.
pub fn needs_quit_delay(evt: &Event, keybinds: &Keybinds) -> bool {
    matches!(evt, Event::Key(_)) && (keybinds.is_quit(evt) || keybinds.is_confirm(evt))
}
