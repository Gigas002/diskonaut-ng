mod file_to_delete;
/// Files and folders, and the tree of them.
pub mod files;

#[cfg(test)]
mod tests;

pub use file_to_delete::*;
pub use files::*;
