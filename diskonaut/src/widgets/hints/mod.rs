//! Key names shown on screen, from the configured keybinds.

use crate::config::Keybinds;

/// The configured keys, as shown.
#[derive(Debug, Clone)]
pub struct KeyHints {
    /// Enter a folder.
    pub enter: String,
    /// Go up; dismiss an error.
    pub parent: String,
    /// Delete.
    pub delete: String,
    /// Zoom in, out, reset: `+/-/0`.
    pub zoom: String,
    /// Quit.
    pub quit: String,
    /// Yes.
    pub confirm: String,
    /// No.
    pub cancel: String,
}

impl KeyHints {
    /// The keys of `keybinds`.
    pub fn new(keybinds: &Keybinds) -> Self {
        Self {
            enter: keybinds.enter.to_string(),
            parent: keybinds.parent.to_string(),
            delete: keybinds.delete.to_string(),
            zoom: format!(
                "{}/{}/{}",
                keybinds.zoom_in, keybinds.zoom_out, keybinds.reset_zoom
            ),
            quit: keybinds.quit.to_string(),
            confirm: keybinds.confirm.to_string(),
            cancel: keybinds.cancel.to_string(),
        }
    }

    /// `(y/n)`, with the configured keys.
    pub fn yes_no(&self) -> String {
        format!("({}/{})", self.confirm, self.cancel)
    }
}

#[cfg(test)]
mod tests;
