//! The theme: every color and style diskonaut draws with, in one place.

use ratatui::style::{Color, Modifier, Style};

#[cfg(test)]
mod tests;

/// Bold, in the terminal's colors.
pub fn bold() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}

/// The terminal's own look, every modifier off.
pub fn reset() -> Style {
    Style::default()
        .fg(Color::Reset)
        .bg(Color::Reset)
        .remove_modifier(Modifier::all())
}

/// The box of small files, its legend's mark, an empty folder: dark on white.
pub fn small_files() -> Style {
    Style::default().bg(Color::White).fg(Color::Black)
}

/// The styles of a tile.
pub mod tile {
    use ratatui::style::{Color, Modifier, Style};

    /// A tile's fill, and the styles of its two lines of text.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct TileStyle {
        /// Behind the text; none leaves the tile's inside as it is.
        pub fill: Option<Style>,
        /// The name.
        pub first_line: Style,
        /// The size.
        pub second_line: Style,
    }

    /// A file: plain; selected, magenta on grey.
    pub fn file(selected: bool) -> TileStyle {
        if selected {
            let text = Style::default()
                .fg(Color::Magenta)
                .bg(Color::Gray)
                .add_modifier(Modifier::BOLD);
            TileStyle {
                fill: Some(Style::default().fg(Color::Gray).bg(Color::Gray)),
                first_line: text,
                second_line: text,
            }
        } else {
            TileStyle {
                fill: None,
                first_line: Style::default(),
                second_line: Style::default(),
            }
        }
    }

    /// A folder: its name blue and bold; selected, on blue.
    pub fn folder(selected: bool) -> TileStyle {
        if selected {
            TileStyle {
                fill: Some(Style::default().fg(Color::Blue).bg(Color::Blue)),
                first_line: Style::default()
                    .fg(Color::White)
                    .bg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
                second_line: Style::default().fg(Color::Black).bg(Color::Blue),
            }
        } else {
            TileStyle {
                fill: None,
                first_line: Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
                second_line: Style::default(),
            }
        }
    }
}

/// The styles of a dialog: bold on black, in its tone's color.
pub mod dialog {
    use ratatui::style::{Color, Modifier, Style};

    fn on_black(color: Color) -> Style {
        Style::default()
            .bg(Color::Black)
            .fg(color)
            .add_modifier(Modifier::BOLD)
    }

    /// Deleting, an error: red.
    pub fn danger() -> Style {
        on_black(Color::Red)
    }

    /// A question: white.
    pub fn neutral() -> Style {
        on_black(Color::White)
    }

    /// Something not allowed now: yellow.
    pub fn warning() -> Style {
        on_black(Color::Yellow)
    }
}

/// The styles of the title line.
pub mod title {
    use ratatui::style::{Color, Modifier, Style};

    /// Its text: yellow, bold once scanning is done.
    pub fn base(bold: bool) -> Style {
        let style = Style::default().fg(Color::Yellow);
        if bold {
            style.add_modifier(Modifier::BOLD)
        } else {
            style
        }
    }

    /// Read errors and running as root, over `base`.
    pub fn alert(base: Style) -> Style {
        base.fg(Color::Red)
    }

    /// The folder the user is in, over `base`.
    pub fn place(base: Style) -> Style {
        base.fg(Color::Green)
    }

    /// The `|` between its two sides, over `base`.
    pub fn separator(base: Style) -> Style {
        base.fg(Color::White)
    }

    /// Its left side while the space freed flashes.
    pub fn flash() -> Style {
        Style::default().bg(Color::Yellow).fg(Color::Black)
    }

    /// Its right side when the user can't go up from where they are.
    pub fn path_error() -> Style {
        Style::default().bg(Color::Red).fg(Color::White)
    }
}

/// The name of the selected folder in the bottom line: blue and bold.
pub fn selected_folder_name() -> Style {
    Style::default()
        .fg(Color::Blue)
        .add_modifier(Modifier::BOLD)
}
