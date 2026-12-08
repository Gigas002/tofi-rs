//! tofi-rs's design system tokens and renderer contract: the launcher's look, frame payload,
//! clip geometry, and errors. Zero rendering dependencies, no domain types, and no Wayland.
//!
//! - [`tokens`]: colours, [`Look`](tokens::look::Look), and resolved themes;
//! - [`layout`]: [`Frame`](layout::Frame), [`Clip`](layout::Clip), clip geometry, and
//!   match-highlight lookup shared by every renderer backend;
//! - [`error`]: [`Error`] and [`Result`].

pub mod error;
pub mod layout;
pub mod tokens;

pub use error::{Error, Result};
