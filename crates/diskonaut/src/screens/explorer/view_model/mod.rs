//! What the explorer shows, built from its state without drawing: the title's values and
//! which of its parts show in this mode, the grid's boxes, the bottom lines, the dialog.
//! The screen must be fitted to the terminal first ([`ExplorerScreen::fit`]), so the tiles
//! are laid out.

use std::path::PathBuf;

use diskonaut_core::tiles::Tile;
use diskonaut_tui_ui::molecules::dialog::Dialog;
use diskonaut_tui_ui::molecules::grid::Cell;
use ratatui::layout::Rect;

use super::{ExplorerScreen, Mode};
use crate::widgets::dialogs;
use crate::widgets::hints::KeyHints;
use crate::widgets::tile;
use crate::widgets::title::FolderInfo;

#[cfg(test)]
mod tests;

/// The title line.
#[derive(Debug, Clone, PartialEq)]
pub struct TitleVm {
    /// The scanned folder.
    pub base: FolderInfo,
    /// The folder the user is in.
    pub current: FolderInfo,
    /// Bytes deleted so far.
    pub space_freed: u128,
    /// Scanning: the animation's step.
    pub loading: Option<u64>,
    /// The path shows red.
    pub path_error: bool,
    /// The space freed flashes.
    pub flash: bool,
    /// Entries that could not be read.
    pub read_errors: u64,
    /// How many of the largest entries the zoom hides (0: none, or not shown).
    pub zoom: usize,
    /// Running as root.
    pub running_as_root: bool,
}

/// The bottom lines.
#[derive(Debug, Clone)]
pub struct BottomVm {
    /// The keys, as shown.
    pub hints: KeyHints,
    /// The selected tile.
    pub selected: Option<Tile>,
    /// The last path read, while scanning.
    pub last_read_path: Option<PathBuf>,
    /// Delete is left out of the keys: refused while scanning.
    pub hide_delete: bool,
    /// The small-files legend is left out: there are none.
    pub hide_legend: bool,
}

/// The screen with a treemap.
#[derive(Debug, Clone)]
pub struct MainVm {
    /// The title line.
    pub title: TitleVm,
    /// The grid's boxes.
    pub cells: Vec<Cell>,
    /// The selected box.
    pub selected: Option<usize>,
    /// Where the small entries' corner starts.
    pub small_files: Option<(u16, u16)>,
    /// The bottom lines.
    pub bottom: BottomVm,
    /// The dialog over everything.
    pub dialog: Option<Dialog>,
}

/// The whole screen.
#[derive(Debug, Clone)]
pub enum ExplorerVm {
    /// The terminal is too small: only a message.
    TooSmall,
    /// The treemap and what goes with it.
    Main(Box<MainVm>),
}

/// What `screen` shows on a terminal of `area`.
pub fn build(screen: &ExplorerScreen, area: Rect) -> ExplorerVm {
    // The title and bottom lines of the scan in progress: while loading, over the warning,
    // and over the quit dialog opened before the scan finished.
    let scanning = match screen.mode {
        Mode::Loading | Mode::WarningMessage => true,
        Mode::Exiting { app_loaded } => !app_loaded,
        _ => false,
    };
    let dialog = match &screen.mode {
        Mode::ScreenTooSmall => return ExplorerVm::TooSmall,
        Mode::Loading | Mode::Normal => None,
        Mode::DeleteFile(file) => Some(dialogs::delete(file, screen.deleting, &screen.hints, area)),
        Mode::ErrorMessage(message) => Some(dialogs::error(message, &screen.hints, area)),
        Mode::Exiting { .. } => Some(dialogs::confirm_quit(&screen.hints, area)),
        Mode::WarningMessage => Some(dialogs::scanning_warning(area)),
    };
    let tree = &screen.file_tree;
    let board = &screen.board;
    let title = TitleVm {
        base: FolderInfo {
            path: tree.path_in_filesystem.clone(),
            size: tree.get_total_size(),
            num_descendants: tree.get_total_descendants(),
        },
        current: FolderInfo {
            path: tree.get_current_path(),
            size: tree.get_current_folder_size(),
            num_descendants: tree.get_current_folder().num_descendants,
        },
        space_freed: tree.space_freed,
        loading: scanning.then_some(screen.progress),
        path_error: screen.path_red_until.is_some(),
        // Not while asking to delete, nor while scanning.
        flash: screen.flash_until.is_some()
            && !scanning
            && !matches!(screen.mode, Mode::DeleteFile(_)),
        read_errors: tree.failed_to_read,
        // The warning leaves the zoom out.
        zoom: if matches!(screen.mode, Mode::WarningMessage) {
            0
        } else {
            board.zoom_level
        },
        running_as_root: screen.running_as_root,
    };
    let bottom = BottomVm {
        hints: screen.hints.clone(),
        selected: board.currently_selected().cloned(),
        last_read_path: if scanning {
            screen.last_read_path.clone()
        } else {
            None
        },
        hide_delete: scanning,
        hide_legend: board.unrenderable_tile_coordinates.is_none(),
    };
    ExplorerVm::Main(Box::new(MainVm {
        title,
        cells: board.tiles.iter().map(tile::cell).collect(),
        selected: board.selected_index,
        small_files: board.unrenderable_tile_coordinates,
        bottom,
        dialog,
    }))
}
