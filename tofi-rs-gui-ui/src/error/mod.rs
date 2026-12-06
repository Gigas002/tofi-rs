//! What drawing can fail with.

use thiserror::Error;

/// A drawing failure, or a colour that could not be read.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Cairo or Pango failed; the text says at what.
    #[error("Renderer error: {0}")]
    Cairo(String),

    /// A colour string that is not `RGB`, `RGBA`, `RRGGBB` or `RRGGBBAA` hex.
    #[error("Invalid value: {0}")]
    InvalidColor(String),
}

/// `std::result::Result` with this crate's [`enum@Error`].
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests;
