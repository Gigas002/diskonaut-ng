//! Terminal layout rectangle (TUI-agnostic).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
/// A rectangle of terminal cells.
pub struct Area {
    /// Its left column.
    pub x: u16,
    /// Its top row.
    pub y: u16,
    /// Its width in columns.
    pub width: u16,
    /// Its height in rows.
    pub height: u16,
}
