use crate::model::Folder;
use crate::tiles::Area;
use crate::tiles::files_in_folder::FileType;
use crate::tiles::{FileMetadata, Tile, TreeMap, files_in_folder};

/// The tiles of the folder the user is in, laid out on an area, and which one is selected.
pub struct Board {
    /// The tiles, largest first.
    pub tiles: Vec<Tile>,
    /// Where the tiles too small to draw start, if any: everything right and below is
    /// "small files".
    pub unrenderable_tile_coordinates: Option<(u16, u16)>,
    /// The selected tile, if any.
    pub selected_index: Option<usize>, // None means nothing is selected
    /// The selection and zoom of each folder above, to restore on the way back up.
    pub previous_indices_and_zoom_level: Vec<(Option<usize>, usize)>, // Stack of previous stats
    /// How many of the largest entries are hidden, to show the smaller ones bigger.
    pub zoom_level: usize,
    area: Area,
    files: Vec<FileMetadata>,
}

impl Board {
    /// A board of `folder`'s entries, with no area yet.
    pub fn new(folder: &Folder) -> Self {
        Board {
            tiles: vec![],
            unrenderable_tile_coordinates: None,
            files: files_in_folder(folder, 0),
            selected_index: None,
            previous_indices_and_zoom_level: vec![],
            zoom_level: 0,
            area: Area::default(),
        }
    }
    /// Shows `folder`'s entries, at the current zoom.
    pub fn change_files(&mut self, folder: &Folder) {
        self.files = files_in_folder(folder, self.zoom_level);
        self.fill();
    }
    /// Lays the tiles out on `area`; nothing changes if it is the same area.
    pub fn change_area(&mut self, area: &Area) {
        if self.area != *area {
            self.area = *area;
            self.fill();
        }
    }
    fn fill(&mut self) {
        let mut tree_map = TreeMap::new(&self.area);
        tree_map.populate_tiles(self.files.iter().collect());
        self.tiles = tree_map.tiles;
        self.unrenderable_tile_coordinates = tree_map.unrenderable_tile_coordinates;
    }
    /// The selected tile's index.
    pub fn get_selected_index(&self) -> Option<usize> {
        self.selected_index
    }
    /// Selects the tile at `next_index`.
    pub fn set_selected_index(&mut self, next_index: &usize) {
        self.selected_index = Some(*next_index);
    }
    /// Whether a tile is selected.
    pub fn has_selected_index(&self) -> bool {
        self.selected_index.is_some()
    }
    /// Selects nothing.
    pub fn reset_selected_index(&mut self) {
        self.selected_index = None;
    }
    /// The selected tile.
    pub fn currently_selected(&self) -> Option<&Tile> {
        match &self.selected_index {
            Some(selected_index) => self.tiles.get(*selected_index),
            None => None,
        }
    }
    /// The selection and zoom saved when going down into the current folder.
    pub fn pop_previous_index_and_zoom_level(&mut self) -> Option<(Option<usize>, usize)> {
        self.previous_indices_and_zoom_level.pop()
    }
    /// Selects the largest folder, if there is one.
    pub fn move_to_largest_folder(&mut self) {
        let next_index = self
            .tiles
            .iter()
            .enumerate()
            .filter(|(_, tile)| tile.file_type == FileType::Folder)
            .map(|(index, _)| index)
            .next();

        if let Some(index) = next_index {
            self.set_selected_index(&index);
        }
    }
    /// Selects the tile right of the selected one that overlaps it most; none at the edge, the
    /// first tile when nothing was selected.
    pub fn move_selected_right(&mut self) {
        match self.currently_selected() {
            Some(currently_selected) => {
                let next_index = self
                    .tiles
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.is_directly_right_of(currently_selected)
                            && c.horizontally_overlaps_with(currently_selected)
                    })
                    // get the index of the tile with the most overlap with currently selected
                    .max_by_key(|(_, c)| c.get_horizontal_overlap_with(currently_selected))
                    .map(|(index, _)| index);
                match next_index {
                    Some(i) => self.set_selected_index(&i),
                    None => self.reset_selected_index(), // move off the edge of the screen resets selection
                }
            }
            None => self.set_selected_index(&0),
        }
    }
    /// Selects the tile left of the selected one that overlaps it most; none at the edge, the
    /// first tile when nothing was selected.
    pub fn move_selected_left(&mut self) {
        match self.currently_selected() {
            Some(currently_selected) => {
                let next_index = self
                    .tiles
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.is_directly_left_of(currently_selected)
                            && c.horizontally_overlaps_with(currently_selected)
                    })
                    // get the index of the tile with the most overlap with currently selected
                    .max_by_key(|(_, c)| c.get_horizontal_overlap_with(currently_selected))
                    .map(|(index, _)| index);
                match next_index {
                    Some(i) => self.set_selected_index(&i),
                    None => self.reset_selected_index(), // move off the edge of the screen resets selection
                }
            }
            None => self.set_selected_index(&0),
        }
    }
    /// Selects the tile below the selected one that overlaps it most; none at the edge, the
    /// first tile when nothing was selected.
    pub fn move_selected_down(&mut self) {
        match self.currently_selected() {
            Some(currently_selected) => {
                let next_index = self
                    .tiles
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.is_directly_below(currently_selected)
                            && c.vertically_overlaps_with(currently_selected)
                    })
                    // get the index of the tile with the most overlap with currently selected
                    .max_by_key(|(_, c)| c.get_vertical_overlap_with(currently_selected))
                    .map(|(index, _)| index);
                match next_index {
                    Some(i) => self.set_selected_index(&i),
                    None => self.reset_selected_index(), // move off the edge of the screen resets selection
                }
            }
            None => self.set_selected_index(&0),
        }
    }
    /// Selects the tile above the selected one that overlaps it most; none at the edge, the
    /// first tile when nothing was selected.
    pub fn move_selected_up(&mut self) {
        match self.currently_selected() {
            Some(currently_selected) => {
                let next_index = self
                    .tiles
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        c.is_directly_above(currently_selected)
                            && c.vertically_overlaps_with(currently_selected)
                    })
                    // get the index of the tile with the most overlap with currently selected
                    .max_by_key(|(_, c)| c.get_vertical_overlap_with(currently_selected))
                    .map(|(index, _)| index);
                match next_index {
                    Some(i) => self.set_selected_index(&i),
                    None => self.reset_selected_index(), // move off the edge of the screen resets selection
                }
            }
            None => self.set_selected_index(&0),
        }
    }
    /// Hides one more of `folder`'s largest entries, while some are left.
    pub fn zoom_in(&mut self, folder: &Folder) {
        if self.zoom_level < self.files.len() {
            self.zoom_level += 1;
            self.files = files_in_folder(folder, self.zoom_level);
            self.fill();
        }
    }
    /// Shows one more of `folder`'s largest entries again.
    pub fn zoom_out(&mut self, folder: &Folder) {
        if self.zoom_level > 0 {
            self.zoom_level -= 1;
            self.files = files_in_folder(folder, self.zoom_level);
            self.fill();
        }
    }
    /// Shows all of `folder`'s entries.
    pub fn reset_zoom(&mut self, folder: &Folder) {
        self.zoom_level = 0;
        self.files = files_in_folder(folder, self.zoom_level);
        self.fill();
    }
    /// Sets the zoom to none, without laying the tiles out again.
    pub fn reset_zoom_index(&mut self) {
        self.zoom_level = 0;
    }
    /// Sets the zoom to `index`, without laying the tiles out again.
    pub fn set_zoom_index(&mut self, index: usize) {
        self.zoom_level = index;
    }
    /// Saves the selection and zoom, before going down into a folder.
    pub fn record_current_index_and_zoom_level(&mut self) {
        self.previous_indices_and_zoom_level
            .push((self.get_selected_index(), self.zoom_level));
    }
}
