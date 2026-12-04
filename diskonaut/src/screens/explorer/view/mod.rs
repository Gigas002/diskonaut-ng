//! Draws the explorer's view model: the title on the first line, the bottom lines on the
//! last two, the grid between, and the dialog over everything; or only the too-small
//! message.

use diskonaut_tui_ui::atoms::too_small::TermTooSmall;
use diskonaut_tui_ui::molecules::grid::Grid;
use ratatui::Frame;
use ratatui::widgets::Widget;

use super::layout;
use super::view_model::{ExplorerVm, MainVm};
use crate::widgets::bottom_line::BottomLine;
use crate::widgets::title::TitleLine;

#[cfg(test)]
mod tests;

/// Draws `vm` over the whole frame.
pub fn draw(frame: &mut Frame, vm: &ExplorerVm) {
    let area = frame.area();
    let buf = frame.buffer_mut();
    let main = match vm {
        ExplorerVm::TooSmall => {
            TermTooSmall::new().render(area, buf);
            return;
        }
        ExplorerVm::Main(main) => main,
    };
    let MainVm {
        title,
        cells,
        selected,
        small_files,
        bottom,
        dialog,
    } = main.as_ref();
    let (title_area, grid_area, bottom_area) = layout(area);

    let mut title_line =
        TitleLine::new(title.base.clone(), title.current.clone(), title.space_freed)
            .path_error(title.path_error)
            .flash_space(title.flash)
            .zoom_level(title.zoom)
            .read_errors(title.read_errors)
            .running_as_root(title.running_as_root);
    if let Some(progress) = title.loading {
        title_line = title_line.progress_indicator(progress).show_loading();
    }
    title_line.render(title_area, buf);

    Grid {
        cells,
        selected: *selected,
        small_files: *small_files,
    }
    .render(grid_area, buf);

    let mut bottom_line = BottomLine::new(&bottom.hints)
        .currently_selected(bottom.selected.as_ref())
        .last_read_path(bottom.last_read_path.as_ref())
        .hide_small_files_legend(bottom.hide_legend);
    if bottom.hide_delete {
        bottom_line = bottom_line.hide_delete();
    }
    bottom_line.render(bottom_area, buf);

    if let Some(dialog) = dialog {
        dialog.clone().render(area, buf);
    }
}
