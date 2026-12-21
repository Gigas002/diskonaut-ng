//! The dialogs over the treemap: quitting, deleting (asking, then in progress), an error,
//! and deleting refused while scanning. Each is the design system's dialog with its lines
//! fitted to the dialog's width on a screen of `screen`.

use diskonaut_core::FileToDelete;
use diskonaut_core::format::{truncate_end, truncate_middle};
use diskonaut_core::tiles::FileType;
use diskonaut_tui_ui::atoms::text::width;
use diskonaut_tui_ui::molecules::dialog::{self, Dialog, Line};
use diskonaut_tui_ui::tokens::theme;
use ratatui::layout::Rect;

use crate::widgets::hints::KeyHints;

#[cfg(test)]
mod tests;

fn line(row: i16, text: impl Into<String>) -> Line {
    Line {
        row,
        text: text.into(),
    }
}

/// "Are you sure you want to quit?", or a shorter form, and the yes and no keys.
pub fn confirm_quit(hints: &KeyHints, screen: Rect) -> Dialog {
    let area = dialog::area(screen);
    let text_width = dialog::text_width(area);
    let question = [
        "Are you sure you want to quit?",
        "Sure you want to quit?",
        "Really quit?",
        "Quit?",
    ]
    .iter()
    // Some room on both sides.
    .find(|line| area.width >= (line.chars().count() as u16) + 10)
    .map_or_else(String::new, |line| truncate_middle(line, text_width));
    Dialog {
        style: theme::dialog::neutral(),
        lines: vec![line(-2, question), line(3, hints.yes_no())],
    }
}

/// The full path when it fits, else the name, shortened in the middle. Names need not be
/// UTF-8: they are shown lossily.
fn file_name_line(file_to_delete: &FileToDelete, max_len: u16) -> String {
    let full_path = file_to_delete.full_path().to_string_lossy().into_owned();
    if max_len > width(&full_path) {
        return full_path;
    }
    let file_name = file_to_delete
        .path_to_file
        .last()
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    truncate_middle(&file_name, max_len)
}

/// Asks to delete `file_to_delete`, naming it; while `in_progress`, says it is being deleted.
pub fn delete(
    file_to_delete: &FileToDelete,
    in_progress: bool,
    hints: &KeyHints,
    screen: Rect,
) -> Dialog {
    let max_text_len = dialog::text_width(dialog::area(screen));
    let file_name = file_name_line(file_to_delete, max_text_len);
    let lines = if in_progress {
        vec![line(-1, "Deleting"), line(1, file_name)]
    } else {
        let question = match file_to_delete.file_type {
            FileType::File if max_text_len >= 17 => "Delete this file?".to_string(),
            FileType::File => "Delete?".to_string(),
            FileType::Folder => {
                let children = file_to_delete.num_descendants.unwrap_or_default();
                let full_line = format!("Delete folder with {children} children?");
                if max_text_len >= width(&full_line) {
                    full_line
                } else {
                    "Delete folder?".to_string()
                }
            }
        };
        vec![
            line(-3, question),
            line(0, file_name),
            line(3, hints.yes_no()),
        ]
    };
    Dialog {
        style: theme::dialog::danger(),
        lines,
    }
}

/// The first of `texts` that fits in `max_len` columns, if any.
fn first_fitting(texts: &[String], max_len: u16) -> Option<&String> {
    texts
        .iter()
        .find(|text| max_len >= text.chars().count() as u16)
}

/// `message`, cut at the end to fit (its beginning tends to matter most), and how to dismiss
/// it.
pub fn error(message: &str, hints: &KeyHints, screen: Rect) -> Dialog {
    let text_max_length = dialog::text_width(dialog::area(screen));
    let dismiss = &hints.parent;
    let controls = [
        format!("(Press <{dismiss}> to dismiss)"),
        format!("(<{dismiss}> to dismiss)"),
    ];
    let mut lines = vec![line(-2, truncate_end(message, text_max_length))];
    lines.extend(first_fitting(&controls, text_max_length).map(|text| line(2, text.clone())));
    Dialog {
        style: theme::dialog::danger(),
        lines,
    }
}

/// Deleting is refused while scanning, said as long as it fits.
pub fn scanning_warning(screen: Rect) -> Dialog {
    let area = dialog::area(screen);
    let text_max_length = dialog::text_width(area);
    let warning = [
        "Sorry, deletion is only allowed once the scanning has completed",
        "Deletion is not allowed while scanning",
        "Can't delete while scanning",
        "Can't delete now",
    ]
    .iter()
    // Some room on both sides; cut at the end, where it matters least.
    .find(|line| area.width >= (line.chars().count() as u16) + 5)
    .map_or_else(String::new, |line| truncate_end(line, text_max_length));
    let controls = [
        "(Press any key to dismiss)".to_string(),
        "(any key to dismiss)".to_string(),
    ];
    let mut lines = vec![line(-2, warning)];
    lines.extend(first_fitting(&controls, text_max_length).map(|text| line(2, text.clone())));
    Dialog {
        style: theme::dialog::warning(),
        lines,
    }
}
