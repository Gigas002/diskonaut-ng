use thiserror::Error;

/// Errors from scan, model, and OS helpers in `diskonaut-core`.
#[derive(Debug, Error)]
pub enum DiskonautError {
    #[error(transparent)]
    /// Reading the filesystem failed.
    Io(#[from] std::io::Error),
}
