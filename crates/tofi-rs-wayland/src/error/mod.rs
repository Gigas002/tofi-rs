//! What the connection can fail with.

use thiserror::Error;

/// A Wayland failure; the text says what failed.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// A Wayland protocol or connection error.
    #[error("Wayland error: {0}")]
    Wayland(String),
}

/// `std::result::Result` with this crate's [`enum@Error`].
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests;
