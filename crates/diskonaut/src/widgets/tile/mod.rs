//! A tile as a box of the grid: its name (with the number of entries of a folder, when it
//! fits) and its size (with its share, when it fits), each fitted to the tile's width.

use diskonaut_tui_ui::molecules::grid::{Cell, Kind};

use diskonaut_core::format::{DisplaySize, DisplaySizeRounded, truncate_middle};
use diskonaut_core::tiles::{FileType, Tile};

fn tile_first_line(tile: &Tile) -> String {
    let max_text_length = tile.width.saturating_sub(2);
    let name = &tile.name.to_string_lossy();
    let descendant_count = &tile.descendants;
    let filename_text = match tile.file_type {
        FileType::File => format!("{}", name),
        FileType::Folder => format!("{}/", name),
    };
    match tile.file_type {
        FileType::File => truncate_middle(&filename_text, max_text_length),
        FileType::Folder => {
            let descendant_count = descendant_count.unwrap_or_default();
            let short_descendants_indication = format!("(+{})", descendant_count);
            let long_descendants_indication = format!("(+{} descendants)", descendant_count);
            if filename_text.len() + long_descendants_indication.len() <= max_text_length as usize {
                format!("{} {}", filename_text, long_descendants_indication)
            } else if filename_text.len() + short_descendants_indication.len()
                <= max_text_length as usize
            {
                format!("{} {}", filename_text, short_descendants_indication)
            } else {
                truncate_middle(&filename_text, max_text_length)
            }
        }
    }
}

fn tile_second_line(tile: &Tile) -> String {
    let max_text_length = tile.width.saturating_sub(2);
    let percentage = &tile.percentage;
    let display_size = DisplaySize(tile.size as f64);
    let display_size_rounded = DisplaySizeRounded(tile.size as f64);
    let display_size = format!("{}", display_size);
    let display_size_rounded = format!("{}", display_size_rounded);
    if max_text_length >= display_size.len() as u16 + 7 {
        // 7 == "(100%)" + 1 space
        format!("{} ({:.0}%)", display_size, percentage * 100.0)
    } else if max_text_length > display_size.len() as u16 {
        display_size
    } else if max_text_length > display_size_rounded.len() as u16 {
        display_size_rounded
    } else if max_text_length > 6 {
        // 6 == "(100%)"
        format!("({:.0}%)", (percentage * 100.0).round())
    } else if max_text_length >= 4 {
        // 4 == "100%"
        format!("{:.0}%", (percentage * 100.0).round())
    } else {
        // Narrower than any tile the treemap lays out.
        String::new()
    }
}

/// `tile` as a box of the grid: its name and size fitted to its width.
pub fn cell(tile: &Tile) -> Cell {
    Cell {
        x: tile.x,
        y: tile.y,
        width: tile.width,
        height: tile.height,
        first_line: tile_first_line(tile),
        second_line: tile_second_line(tile),
        kind: match tile.file_type {
            FileType::File => Kind::File,
            FileType::Folder => Kind::Folder,
        },
    }
}

#[cfg(test)]
mod tests;
