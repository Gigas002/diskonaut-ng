pub mod area;
/// The board: tiles and the selection.
pub mod board;

/// A folder's entries, sized for the treemap.
pub mod files_in_folder;
/// Rectangles in fractions of cells.
pub mod rect_float;
#[cfg(test)]
mod tests;
/// A laid-out entry.
pub mod tile;
/// The squarified treemap layout.
pub mod treemap;

pub use area::*;
pub use board::*;
pub use files_in_folder::*;
pub use rect_float::*;
pub use tile::*;
pub use treemap::*;
