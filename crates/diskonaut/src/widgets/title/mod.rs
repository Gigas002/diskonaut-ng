//! The title line: the scanned folder's total and the space freed on the left; the
//! folder's path and where the user is in it on the right; read errors, running as root and
//! the zoom where they apply; the scanning animation while scanning.

use ::ratatui::buffer::Buffer;
use ::ratatui::layout::Rect;
use ::ratatui::widgets::Widget;
use ::std::path::PathBuf;

use diskonaut_core::format::DisplaySize;
use diskonaut_tui_ui::tokens::theme;

pub mod telescope;

use telescope::{CellSizeOpt, TitleTelescope};

/// A folder's path, size and number of entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderInfo {
    /// Its path.
    pub path: PathBuf,
    /// Its size in bytes.
    pub size: u128,
    /// How many entries are under it.
    pub num_descendants: u64,
}

/// The title line.
pub struct TitleLine {
    base_path_info: FolderInfo,
    current_path_info: FolderInfo,
    space_freed: u128,
    show_loading: bool,
    progress_indicator: u64,
    read_errors: Option<u64>,
    flash_space: bool,
    path_error: bool,
    zoom_level: Option<usize>,
    running_as_root: bool,
}

impl TitleLine {
    /// The title of `base_path_info`, the user in `current_path_info`, `space_freed` bytes
    /// freed.
    pub fn new(
        base_path_info: FolderInfo,
        current_path_info: FolderInfo,
        space_freed: u128,
    ) -> Self {
        Self {
            base_path_info,
            current_path_info,
            space_freed,
            progress_indicator: 0,
            read_errors: None,
            show_loading: false,
            flash_space: false,
            path_error: false,
            zoom_level: None,
            running_as_root: false,
        }
    }
    /// Shows the scan in progress.
    pub fn show_loading(mut self) -> Self {
        self.show_loading = true;
        self
    }
    /// Flashes the space freed.
    pub fn flash_space(mut self, flash_space: bool) -> Self {
        self.flash_space = flash_space;
        self
    }
    /// Marks the path: the user can't go up from here.
    pub fn path_error(mut self, path_error: bool) -> Self {
        self.path_error = path_error;
        self
    }
    /// The scanning animation's step.
    pub fn progress_indicator(mut self, progress_indicator: u64) -> Self {
        self.progress_indicator = progress_indicator;
        self
    }
    /// Shows how many entries could not be read, when some could not.
    pub fn read_errors(mut self, read_errors: u64) -> Self {
        if read_errors > 0 {
            self.read_errors = Some(read_errors);
        }
        self
    }
    /// Warns that the program runs as root.
    pub fn running_as_root(mut self, running_as_root: bool) -> Self {
        self.running_as_root = running_as_root;
        self
    }

    /// Shows how many of the largest entries the zoom hides, when it hides some.
    pub fn zoom_level(mut self, zoom_level: usize) -> Self {
        if zoom_level > 0 {
            self.zoom_level = Some(zoom_level);
        }
        self
    }
}

impl Widget for TitleLine {
    fn render(self, rect: Rect, buf: &mut Buffer) {
        let base_path = &self.base_path_info.path.to_string_lossy().into_owned();
        let current_path = {
            let mut current_path_relative_to_base = PathBuf::new();
            let base_path_len = self.base_path_info.path.iter().count();
            for folder in self.current_path_info.path.iter().skip(base_path_len) {
                current_path_relative_to_base.push(folder);
            }
            current_path_relative_to_base.to_string_lossy().into_owned()
        };
        let separator = if base_path.ends_with(::std::path::MAIN_SEPARATOR) {
            // eg. if base_path is "/", we don't want current path to
            // also start with "/" otherwise we'll have "//path_to_my/location"
            // instead of "/path_to_my/location"
            String::new()
        } else {
            format!("{}", ::std::path::MAIN_SEPARATOR)
        };
        let total_size = DisplaySize(self.base_path_info.size as f64);
        let total_descendants = &self.base_path_info.num_descendants;
        let current_folder_size = DisplaySize(self.current_path_info.size as f64);
        let current_folder_descendants = self.current_path_info.num_descendants;
        let space_freed = DisplaySize(self.space_freed as f64);

        let default_style = theme::title::base(!self.show_loading);
        let mut title_telescope = TitleTelescope::new(default_style);
        if self.show_loading {
            title_telescope.append_to_left_side(vec![
                CellSizeOpt::new(format!(
                    "Scanning: {} ({} files)",
                    total_size, total_descendants
                )),
                CellSizeOpt::new(format!("Scanning: {}", total_size)),
                CellSizeOpt::new(format!("{}", total_size)),
            ]);
        } else {
            title_telescope.append_to_left_side(vec![
                CellSizeOpt::new(format!(
                    "Total: {} ({} files), freed: {}",
                    total_size, total_descendants, space_freed
                )),
                CellSizeOpt::new(format!("Total: {}, freed: {}", total_size, space_freed)),
                CellSizeOpt::new(format!("Total: {}", total_size)),
                CellSizeOpt::new(format!("{}", total_size)),
            ]);
        };
        if let Some(read_errors) = self.read_errors {
            title_telescope.append_to_left_side(vec![
                CellSizeOpt::new(format!(" (failed to read {} files)", read_errors))
                    .style(theme::title::alert(default_style)),
                CellSizeOpt::new(format!(" ({} errors)", read_errors))
                    .style(theme::title::alert(default_style)),
                CellSizeOpt::new(" (errors)".to_string()).style(theme::title::alert(default_style)),
            ]);
        }
        if self.running_as_root {
            title_telescope.append_to_left_side(vec![
                CellSizeOpt::new(" (CAUTION: running as root)".to_string())
                    .style(theme::title::alert(default_style)),
                CellSizeOpt::new(" (running as root)".to_string())
                    .style(theme::title::alert(default_style)),
                CellSizeOpt::new(" (root)".to_string()).style(theme::title::alert(default_style)),
            ]);
        }
        title_telescope.append_to_right_side(vec![CellSizeOpt::new(base_path.to_string())]);
        if !current_path.is_empty() {
            title_telescope.append_to_right_side(vec![
                CellSizeOpt::new(format!(
                    "{}{} ({}, {} files)",
                    separator, current_path, current_folder_size, current_folder_descendants
                ))
                .style(theme::title::place(default_style)),
                CellSizeOpt::new(format!(
                    "{}{} ({})",
                    separator, current_path, current_folder_size
                ))
                .style(theme::title::place(default_style)),
                CellSizeOpt::new(format!("{}{}", separator, current_path))
                    .style(theme::title::place(default_style)),
            ]);
        }
        if let Some(zoom_level) = self.zoom_level {
            title_telescope.append_to_right_side(vec![
                CellSizeOpt::new(format!(
                    " (+{} larger file(s), zoom out to show)",
                    zoom_level
                ))
                .style(theme::title::place(default_style)),
                CellSizeOpt::new(format!(" (+{} larger file(s))", zoom_level))
                    .style(theme::title::place(default_style)),
            ]);
        }

        title_telescope
            .loading(self.show_loading, self.progress_indicator)
            .path_error(self.path_error)
            .size_flash(self.flash_space)
            .render(rect, buf);
    }
}
