//! Cairo and Pango renderer for tofi-rs: draws [`tofi_rs_gui_ui::layout::Frame`] in a
//! [`tofi_rs_gui_ui::tokens::look::Look`] onto a double-buffered canvas over caller-owned
//! memory. No domain types and no Wayland.
//!
//! - [`canvas`]: two ARGB32 frames to draw into in turn;
//! - [`atoms`]: the frame (background, border, outline) and its clip;
//! - [`molecules`]: the launcher, drawn from a [`Frame`](tofi_rs_gui_ui::layout::Frame).

pub mod atoms;
pub mod canvas;
pub mod molecules;
