//! Core disk usage model, treemap layout, directory scanning, and helpers (no TUI); and the
//! ports a frontend drives, [`clock::Clock`] and [`disk::Disk`], each with a fake or a real
//! one.

pub mod clock;
pub mod disk;
/// Errors.
pub mod error;
/// Sizes and text for display.
pub mod format;
/// The folder tree and its sizes.
pub mod model;
/// Operating-system queries.
pub mod os;
pub mod scan;
/// The treemap: tiles laid out by size, and the board that selects among them.
pub mod tiles;

pub use error::DiskonautError;
pub use format::{DisplaySize, DisplaySizeRounded, truncate_end, truncate_middle};
pub use model::{File, FileOrFolder, FileToDelete, FileTree, Folder};
pub use scan::{ScanItem, ScanOptions, scan_folder, scan_into_tree};
pub use tiles::{Area, Board, FileMetadata, FileType, RectFloat, Tile, TreeMap, files_in_folder};
