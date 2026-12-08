//! Pure-Rust `vello_cpu` and Parley renderer for tofi-rs: draws
//! [`tofi_rs_gui_ui::layout::Frame`] in a [`tofi_rs_gui_ui::tokens::look::Look`] onto a
//! double-buffered canvas over caller-owned memory. No domain types, no Wayland, and no
//! Cairo, Pango, or HarfBuzz C libraries.
//!
//! - [`canvas`]: two ARGB8888 frames to draw into in turn, rasterized by `vello_cpu`;
//! - [`atoms`]: the frame (background, border, outline with rounded corners) and its clip;
//! - [`molecules`]: the launcher, drawn from a [`Frame`](tofi_rs_gui_ui::layout::Frame).

pub mod atoms;
pub mod canvas;
pub mod molecules;
