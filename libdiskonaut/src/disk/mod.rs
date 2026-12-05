//! The disk as a port: what deleting needs, so it can be driven by a fake in tests.
//! [`RealDisk`] is the real one.

use std::fs;
use std::io;
use std::path::Path;

#[cfg(test)]
mod tests;

/// Where entries are deleted.
pub trait Disk {
    /// Removes the entry at `path`: a folder with everything in it, a file, or a link
    /// itself (never what it points to).
    ///
    /// # Errors
    ///
    /// When the entry can't be read or removed.
    fn remove(&self, path: &Path) -> io::Result<()>;
}

/// The filesystem.
#[derive(Debug, Clone, Copy, Default)]
pub struct RealDisk;

impl Disk for RealDisk {
    fn remove(&self, path: &Path) -> io::Result<()> {
        // The entry itself, not what a symlink points to: a link is removed
        // as a file, and one whose target is gone can still be deleted.
        if fs::symlink_metadata(path)?.file_type().is_dir() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        }
    }
}
