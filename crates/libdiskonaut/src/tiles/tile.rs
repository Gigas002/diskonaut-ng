use ::std::ffi::OsString;

use crate::tiles::{FileMetadata, FileType, RectFloat};

#[derive(Clone, Debug)]
/// An entry laid out on the board.
pub struct Tile {
    /// Its left column.
    pub x: u16,
    /// Its top row.
    pub y: u16,
    /// Its width in columns.
    pub width: u16,
    /// Its height in rows.
    pub height: u16,
    /// The entry's name.
    pub name: OsString,
    /// Its size in bytes.
    pub size: u128,
    /// How many entries a folder holds; none for a file.
    pub descendants: Option<u64>,
    /// Its share of the folder, from 0 to 1.
    pub percentage: f64,
    /// Whether it is a file or a folder.
    pub file_type: FileType,
}

impl Tile {
    /// `file_metadata`'s entry on `rect`, rounded to whole cells.
    pub fn new(rect: &RectFloat, file_metadata: &FileMetadata) -> Self {
        let rounded = rect.round();
        Tile {
            x: rounded.x,
            y: rounded.y,
            width: rounded.width,
            height: rounded.height,
            name: file_metadata.name.clone(),
            size: file_metadata.size,
            descendants: file_metadata.descendants,
            percentage: file_metadata.percentage,
            file_type: file_metadata.file_type,
        }
    }
    /// Whether its left edge is `other`'s right edge.
    pub fn is_directly_right_of(&self, other: &Tile) -> bool {
        self.x == other.x + other.width
    }

    /// Whether its right edge is `other`'s left edge.
    pub fn is_directly_left_of(&self, other: &Tile) -> bool {
        self.x + self.width == other.x
    }

    /// Whether its top edge is `other`'s bottom edge.
    pub fn is_directly_below(&self, other: &Tile) -> bool {
        self.y == other.y + other.height
    }

    /// Whether its bottom edge is `other`'s top edge.
    pub fn is_directly_above(&self, other: &Tile) -> bool {
        self.y + self.height == other.y
    }

    /// Whether the rows it spans meet `other`'s.
    pub fn horizontally_overlaps_with(&self, other: &Tile) -> bool {
        (self.y >= other.y && self.y <= (other.y + other.height))
            || ((self.y + self.height) <= (other.y + other.height)
                && (self.y + self.height) > other.y)
            || (self.y <= other.y && (self.y + self.height >= (other.y + other.height)))
            || (other.y <= self.y && (other.y + other.height >= (self.y + self.height)))
    }

    /// Whether the columns it spans meet `other`'s.
    pub fn vertically_overlaps_with(&self, other: &Tile) -> bool {
        (self.x >= other.x && self.x <= (other.x + other.width))
            || ((self.x + self.width) <= (other.x + other.width) && (self.x + self.width) > other.x)
            || (self.x <= other.x && (self.x + self.width >= (other.x + other.width)))
            || (other.x <= self.x && (other.x + other.width >= (self.x + self.width)))
    }

    /// How many columns it shares with `other`.
    pub fn get_vertical_overlap_with(&self, other: &Tile) -> u16 {
        std::cmp::min(self.x + self.width, other.x + other.width) - std::cmp::max(self.x, other.x)
    }

    /// How many rows it shares with `other`.
    pub fn get_horizontal_overlap_with(&self, other: &Tile) -> u16 {
        std::cmp::min(self.y + self.height, other.y + other.height) - std::cmp::max(self.y, other.y)
    }
}
