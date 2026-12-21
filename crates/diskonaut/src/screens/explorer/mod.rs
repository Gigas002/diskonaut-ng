//! The explorer, diskonaut's one screen: the treemap of the folder the user is in, its
//! title and bottom lines, and the dialogs over it. This module holds the state and what
//! keys and the scan do to it; [`view_model`] turns it into what is shown, and [`view`]
//! draws that.
//!
//! Nothing here draws or waits. Where the screen must be drawn again, it marks itself
//! dirty ([`ExplorerScreen::take_dirty`]); where something lasts a moment (the path in red,
//! the space freed flashing), it keeps a deadline the loop wakes up for; deleting is asked
//! of the loop ([`ExplorerScreen::take_pending_delete`]), which has the disk.
//!
//! ```text
//!  Total: 3.6M (63 files), freed: 0 | /data                            <- title
//! ┌──────────────────────────────────────────┬──────────────┐
//! │                                          │ media/ (+5)  │
//! │         locked/ (+2 descendants)         │ 328.0K (9%)  │
//! │               2.2M (61%)                 ├──────────────┤
//! ├──────────────────────────────────────────┤  file1.bin   │
//! │          big/ (+8 descendants)           │ 148.0K (4%)  │
//! │              700.0K (19%)                ├──────────────┤
//! │                                          │xxxxxxxxxxxxxx│  <- small files
//! └──────────────────────────────────────────┴──────────────┘
//!  SELECTED: big/ (700.0K, 8 files)              (x = Small files)
//!  ←↓↑→/<ENTER>/<ESC>: navigate, <d>: del, ...
//! ```
//!
//! Dialogs (quit, delete, an error, deleting refused while scanning) sit in the middle.

use std::fs::Metadata;
use std::io;
use std::mem::ManuallyDrop;
use std::path::PathBuf;
use std::time::Duration;

use diskonaut_core::tiles::{Area, Board};
use diskonaut_core::{FileOrFolder, FileToDelete, FileTree, Folder};
use ratatui::layout::{Constraint, Direction, Layout, Rect};

use crate::ui::input::Actions;
use crate::widgets::hints::KeyHints;

pub mod view;
pub mod view_model;

#[cfg(test)]
mod tests;

/// How long the path stays red, and the space freed flashes.
pub const FLASH: Duration = Duration::from_millis(250);

/// The smallest terminal drawn: below it, only the too-small message.
pub const MIN_WIDTH: u16 = 50;
/// See [`MIN_WIDTH`].
pub const MIN_HEIGHT: u16 = 15;

/// What the screen shows, and so what keys do.
#[derive(Clone, Debug)]
pub enum Mode {
    /// Scanning.
    Loading,
    /// Scanned.
    Normal,
    /// The terminal is smaller than [`MIN_WIDTH`] by [`MIN_HEIGHT`].
    ScreenTooSmall,
    /// Asking to delete an entry.
    DeleteFile(FileToDelete),
    /// Deleting failed.
    ErrorMessage(String),
    /// Asking to quit.
    Exiting {
        /// Whether the scan had finished.
        app_loaded: bool,
    },
    /// Deleting was refused while scanning.
    WarningMessage,
}

/// The explorer's state.
pub struct ExplorerScreen {
    /// What it shows.
    pub mode: Mode,
    /// Whether the scan has finished.
    pub loaded: bool,
    /// The tiles of the folder the user is in.
    pub board: Board,
    /// The scanned tree. Never dropped: freeing a large tree took seconds on exit.
    pub file_tree: ManuallyDrop<FileTree>,
    /// The configured keys, as shown.
    pub hints: KeyHints,
    /// Whether the program runs as root, read at start.
    pub running_as_root: bool,
    /// The scanning animation's step.
    pub progress: u64,
    /// The last path the scan read, shown while scanning.
    pub last_read_path: Option<PathBuf>,
    /// The path shows red until then: the user tried to go up from the top.
    pub path_red_until: Option<Duration>,
    /// The space freed flashes until then: something was deleted.
    pub flash_until: Option<Duration>,
    /// An entry is being deleted (the dialog says so).
    pub deleting: bool,
    pending_delete: Option<FileToDelete>,
    dirty: bool,
    quit: bool,
}

/// Where the title, the grid and the bottom lines go on a screen of `area`.
pub fn layout(area: Rect) -> (Rect, Rect, Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(0)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(10),
            Constraint::Length(2),
        ])
        .split(area);
    // One less in both directions: boxes are drawn from their top left corner, and the
    // last ones' right and bottom borders are one further.
    let grid = Rect {
        x: chunks[1].x,
        y: chunks[1].y,
        width: chunks[1].width.saturating_sub(1),
        height: chunks[1].height.saturating_sub(1),
    };
    (chunks[0], grid, chunks[2])
}

impl ExplorerScreen {
    /// A screen of the scan of `path`, counting files by their apparent size when
    /// `show_apparent_size`; scanning.
    pub fn new(
        path: PathBuf,
        show_apparent_size: bool,
        hints: KeyHints,
        running_as_root: bool,
    ) -> Self {
        let board = Board::new(&Folder::new(&path));
        let file_tree =
            ManuallyDrop::new(FileTree::new(Folder::new(&path), path, show_apparent_size));
        Self {
            mode: Mode::Loading,
            loaded: false,
            board,
            file_tree,
            hints,
            running_as_root,
            progress: 0,
            last_read_path: None,
            path_red_until: None,
            flash_until: None,
            deleting: false,
            pending_delete: None,
            dirty: false,
            quit: false,
        }
    }

    /// Whether it must be drawn again; clears that.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// Whether the user quit.
    pub fn should_quit(&self) -> bool {
        self.quit
    }

    /// Fits the screen to a terminal of `area`, before drawing: switches to the too-small
    /// message below [`MIN_WIDTH`] by [`MIN_HEIGHT`], and lays the tiles out on the grid.
    pub fn fit(&mut self, area: Rect) {
        if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
            self.mode = Mode::ScreenTooSmall;
        }
        let (_, grid, _) = layout(area);
        self.board.change_area(&Area {
            x: grid.x,
            y: grid.y,
            width: grid.width,
            height: grid.height,
        });
    }

    fn render(&mut self) {
        self.dirty = true;
    }

    fn render_and_update_board(&mut self) {
        let current_folder = self.file_tree.get_current_folder();
        self.board.change_files(current_folder);
        self.render();
    }

    // The scan.

    /// Adds a scanned entry; nothing is drawn for it.
    pub fn add_entry(&mut self, metadata: &Metadata, path: PathBuf) {
        self.file_tree.add_entry(metadata, &path);
        self.last_read_path = Some(path);
    }

    /// Counts an entry the scan could not read.
    pub fn read_error(&mut self) {
        self.file_tree.failed_to_read += 1;
    }

    /// The scanning animation's next step, with the tiles of what was scanned so far.
    pub fn loading_tick(&mut self) {
        // Larger steps run the animation faster.
        self.progress += 3;
        self.render_and_update_board();
    }

    /// The scan finished.
    pub fn scan_done(&mut self) {
        self.mode = Mode::Normal;
        self.loaded = true;
        self.render_and_update_board();
    }

    /// The terminal changed size: a dialog closes, the too-small message is checked again.
    pub fn resize(&mut self) {
        self.reset_ui_mode();
        self.render();
    }

    // Time.

    /// The next moment something changes by itself.
    pub fn next_deadline(&self) -> Option<Duration> {
        match (self.path_red_until, self.flash_until) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Ends what lasted until `now`.
    pub fn expire(&mut self, now: Duration) {
        if self.path_red_until.is_some_and(|until| now >= until) {
            self.path_red_until = None;
            self.render();
        }
        if self.flash_until.is_some_and(|until| now >= until) {
            self.flash_until = None;
            self.render();
        }
    }

    // Keys.

    /// Handles a key, or another terminal event (`actions` holds what it matched), at `now`.
    pub fn key(&mut self, actions: Actions, now: Duration) {
        match self.mode.clone() {
            Mode::Loading => self.key_browsing(actions, now, false),
            Mode::Normal => self.key_browsing(actions, now, true),
            Mode::ScreenTooSmall => {
                if actions.quit {
                    self.quit = true;
                }
            }
            Mode::DeleteFile(file_to_delete) => {
                if actions.quit || actions.cancel {
                    self.normal_mode();
                } else if actions.confirm {
                    self.deleting = true;
                    self.pending_delete = Some(file_to_delete);
                    self.render();
                }
            }
            Mode::ErrorMessage(_) => {
                if actions.quit || actions.parent {
                    self.normal_mode();
                }
            }
            Mode::Exiting { .. } => {
                if actions.quit || actions.cancel {
                    self.reset_ui_mode();
                    self.render();
                } else if actions.confirm {
                    self.quit = true;
                }
            }
            // Any event closes the warning; it shows until the next drawing.
            Mode::WarningMessage => self.reset_ui_mode(),
        }
    }

    fn key_browsing(&mut self, actions: Actions, now: Duration, loaded: bool) {
        if actions.quit {
            self.mode = Mode::Exiting {
                app_loaded: self.loaded,
            };
            self.render();
        } else if actions.delete {
            if let Some(file_to_delete) = self.file_to_delete() {
                self.mode = if loaded {
                    Mode::DeleteFile(file_to_delete)
                } else {
                    Mode::WarningMessage
                };
                self.render();
            }
        } else if actions.right {
            self.board.move_selected_right();
            self.render();
        } else if actions.left {
            self.board.move_selected_left();
            self.render();
        } else if actions.down {
            self.board.move_selected_down();
            self.render();
        } else if actions.up {
            self.board.move_selected_up();
            self.render();
        } else if actions.zoom_in {
            self.board.zoom_in(self.file_tree.get_current_folder());
            self.render();
        } else if actions.zoom_out {
            self.board.zoom_out(self.file_tree.get_current_folder());
            self.render();
        } else if actions.reset_zoom {
            self.board.reset_zoom(self.file_tree.get_current_folder());
            self.render();
        } else if actions.enter {
            if !self.board.has_selected_index() {
                self.board.move_to_largest_folder();
            }
            self.enter_selected();
        } else if actions.parent {
            self.go_up(now);
        }
    }

    fn reset_ui_mode(&mut self) {
        match self.mode {
            Mode::Loading | Mode::Normal => {}
            _ => {
                self.mode = if self.loaded {
                    Mode::Normal
                } else {
                    Mode::Loading
                }
            }
        };
    }

    fn normal_mode(&mut self) {
        self.mode = Mode::Normal;
        self.render_and_update_board();
    }

    fn enter_selected(&mut self) {
        self.board.record_current_index_and_zoom_level();
        let Some(tile) = self.board.currently_selected() else {
            return;
        };
        let selected_name = tile.name.clone();
        if let Some(FileOrFolder::Folder(_)) = self.file_tree.item_in_current_folder(&selected_name)
        {
            self.file_tree.enter_folder(&selected_name);
            self.board.reset_zoom_index();
            self.board.reset_selected_index();
            self.render_and_update_board();
        }
    }

    fn go_up(&mut self, now: Duration) {
        let succeeded = self.file_tree.leave_folder();
        if let Some((index, zoom_level)) = self.board.pop_previous_index_and_zoom_level() {
            if let Some(index) = index {
                self.board.set_selected_index(&index);
            }
            self.board.set_zoom_index(zoom_level);
        }
        self.render_and_update_board();
        if !succeeded {
            self.path_red_until = Some(now + FLASH);
        }
    }

    /// The selected entry, as something to delete.
    pub fn file_to_delete(&self) -> Option<FileToDelete> {
        let currently_selected = self.board.currently_selected()?;
        let mut path_to_file = self.file_tree.current_folder_names.clone();
        path_to_file.push(currently_selected.name.clone());
        Some(FileToDelete {
            path_in_filesystem: self.file_tree.path_in_filesystem.clone(),
            path_to_file,
            file_type: currently_selected.file_type,
            num_descendants: currently_selected.descendants,
            size: currently_selected.size,
        })
    }

    // Deleting.

    /// The entry the user confirmed deleting, once: the loop deletes it, after drawing the
    /// dialog saying so, and hands back the result ([`Self::deleted`]).
    pub fn take_pending_delete(&mut self) -> Option<FileToDelete> {
        self.pending_delete.take()
    }

    /// `file_to_delete` was deleted at `now`, or not (`result`): it leaves the tree and the
    /// space freed flashes, or the error is shown.
    pub fn deleted(
        &mut self,
        file_to_delete: &FileToDelete,
        result: io::Result<()>,
        now: Duration,
    ) {
        self.deleting = false;
        match result {
            Ok(()) => {
                self.file_tree.space_freed += file_to_delete.size;
                self.file_tree.delete_file(file_to_delete);
                self.board.reset_selected_index();
                self.mode = Mode::Normal;
                self.render_and_update_board();
                self.flash_until = Some(now + FLASH);
            }
            Err(error) => {
                self.mode = Mode::ErrorMessage(error.to_string());
                self.render();
            }
        }
    }
}
