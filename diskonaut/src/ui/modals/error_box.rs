use ::ratatui::buffer::Buffer;
use ::ratatui::layout::Rect;
use ::ratatui::style::{Color, Modifier, Style};
use ::ratatui::widgets::Widget;

use crate::ui::KeyHints;
use diskonaut_tui_ui::atoms::text::centered_x;

use diskonaut_tui_ui::atoms::lines::draw_filled_rect;
use libdiskonaut::format::truncate_end;

pub struct ErrorBox<'a> {
    error_message: &'a str,
    hints: &'a KeyHints,
}

impl<'a> ErrorBox<'a> {
    pub fn new(error_message: &'a str, hints: &'a KeyHints) -> Self {
        Self {
            error_message,
            hints,
        }
    }
}

impl<'a> Widget for ErrorBox<'a> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let (width, height) = if area.width > 150 {
            (150, 10)
        } else if area.width >= 50 {
            (area.width / 2, 10)
        } else {
            unreachable!("app should not be rendered if window is so small")
        };

        // position self in the middle of the rect
        let x = ((area.x + area.width) / 2) - width / 2;
        let y = ((area.y + area.height) / 2) - height / 2;

        let message_rect = Rect {
            x,
            y,
            width,
            height,
        };
        let fill_style = Style::default()
            .bg(Color::Black)
            .fg(Color::Red)
            .add_modifier(Modifier::BOLD);
        let text_max_length = message_rect.width.saturating_sub(4);

        // here we truncate the end and not the middle because
        // when dealing with error messages, the beginning tends
        // to be the important part
        let error_text = truncate_end(self.error_message, text_max_length);
        let error_text_start_position = centered_x(&message_rect, &error_text);

        let dismiss = &self.hints.parent;
        let controls_text = [
            format!("(Press <{dismiss}> to dismiss)"),
            format!("(<{dismiss}> to dismiss)"),
        ];

        draw_filled_rect(buf, fill_style, &message_rect);
        buf.set_string(
            error_text_start_position,
            message_rect.y + message_rect.height / 2 - 2,
            error_text,
            fill_style,
        );

        for line in controls_text.iter() {
            if text_max_length >= line.chars().count() as u16 {
                let start_position = centered_x(&message_rect, line);
                buf.set_string(
                    start_position,
                    message_rect.y + message_rect.height / 2 + 2,
                    line,
                    fill_style,
                );
                break;
            }
        }
    }
}
