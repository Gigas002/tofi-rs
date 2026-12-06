//! Tofi engine library.
//!
//! # Cargo features
//!
//! | Feature | Role |
//! | --- | --- |
//! | `logging` | Tracing instrumentation; zero-cost without a subscriber |
//!
//! Headless: the Wayland connection is `tofi-rs-wayland`'s, drawing `tofi-rs-gui-ui`'s.

pub mod error;
pub use error::{Error, Result};

pub mod dmenu;
pub mod drun;
pub mod entry;
pub mod input;
pub mod lock;
pub mod matching;
pub mod string_table;
pub mod unicode;

/// Placeholder from before the real APIs landed; it does nothing. Removing it would break
/// the published API, so it stays until the next major version.
#[deprecated(
    since = "1.2.0",
    note = "does nothing; there is nothing to call instead"
)]
pub fn noop() {}
