//! What drawing or colour parsing can fail with.

use thiserror::Error;

/// A drawing failure, or a colour that could not be read.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// A renderer backend failed; the text says at what.
    #[error("Renderer error: {0}")]
    Render(String),

    /// A colour string that is not `RGB`, `RGBA`, `RRGGBB` or `RRGGBBAA` hex.
    #[error("Invalid value: {0}")]
    InvalidColor(String),
}

/// `std::result::Result` with this crate's [`enum@Error`].
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests;
