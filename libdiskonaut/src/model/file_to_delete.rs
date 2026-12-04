use ::std::ffi::OsString;
use ::std::path::PathBuf;

use crate::tiles::FileType;

#[derive(Clone, Debug)]
/// An entry the user chose to delete.
pub struct FileToDelete {
    /// The scanned folder's path.
    pub path_in_filesystem: PathBuf,
    /// The entry's path below it, one name per folder.
    pub path_to_file: Vec<OsString>,
    /// Whether it is a file or a folder.
    pub file_type: FileType,
    /// How many entries a folder holds; none for a file.
    pub num_descendants: Option<u64>,
    /// Its size in bytes.
    pub size: u128,
}

impl FileToDelete {
    /// Its path on disk.
    pub fn full_path(&self) -> PathBuf {
        let mut full_path = self.path_in_filesystem.clone();
        for component in &self.path_to_file {
            full_path.push(component);
        }
        full_path
    }
}
