//! The message shown instead of everything when the terminal is too small: the longest
//! of a few that fits, centred.

use ::ratatui::buffer::Buffer;
use ::ratatui::layout::Rect;
use ::ratatui::widgets::Widget;

use crate::tokens::theme;

#[cfg(test)]
mod tests;

/// The too-small message.
#[derive(Debug, Default)]
pub struct TermTooSmall {}

impl TermTooSmall {
    /// The message.
    pub fn new() -> Self {
        Self {}
    }
}

impl Widget for TermTooSmall {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let text = [
            "Terminal window is too small ¯\\_(ツ)_/¯",
            "Window too small ¯\\_(ツ)_/¯",
            "too small ¯\\_(ツ)_/¯",
            "¯\\_(ツ)_/¯",
            "!!!",
        ];
        for line in text.iter() {
            if area.width >= line.chars().count() as u16 {
                buf.set_string(
                    ((area.x + area.width) / 2) - ((line.chars().count() / 2) as u16),
                    area.y + area.height / 2,
                    line,
                    theme::bold(),
                );
                break;
            }
        }
    }
}
