//! tofi-rs's design system: the launcher's look and how it is drawn, on a canvas over
//! memory the caller gives it. No domain types and no Wayland: it draws what it is told.
//!
//! - [`tokens`]: colours and the [`Look`](tokens::look::Look);
//! - `canvas` (feature `renderer`, as the next two): two frames to draw into in turn;
//! - `atoms`: the frame (background, border, outline) and its clip;
//! - `molecules`: the launcher, drawn from a `Frame`.

#[cfg(feature = "renderer")]
pub mod atoms;
#[cfg(feature = "renderer")]
pub mod canvas;
pub mod error;
#[cfg(feature = "renderer")]
pub mod molecules;
pub mod tokens;

pub use error::{Error, Result};
