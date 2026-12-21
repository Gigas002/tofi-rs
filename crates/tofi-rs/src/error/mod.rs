//! What a run can fail with: each names what failed, for the message tofi exits with.

use thiserror::Error;

/// A failure that ends tofi with exit code 1.
#[derive(Debug, Error)]
pub enum RunError {
    /// The single-instance lock could not be checked.
    #[error("cannot check for another running tofi: {0}")]
    Lock(tofi_rs_core::Error),
    /// No Wayland compositor could be reached, or it lacks what tofi needs.
    #[cfg(feature = "wayland")]
    #[error("cannot connect to Wayland: {0}")]
    Connect(tofi_rs_wayland::Error),
    /// The window could not be created.
    #[cfg(feature = "wayland")]
    #[error("cannot create the window: {0}")]
    Window(tofi_rs_wayland::Error),
    /// The launcher could not be drawn.
    #[cfg(feature = "wayland")]
    #[cfg_attr(not(any(feature = "cairo", feature = "vello")), allow(dead_code))]
    #[error("cannot draw the launcher: {0}")]
    Draw(tofi_rs_gui_ui::Error),
    /// The requested renderer is not compiled into this binary, or none is enabled.
    #[cfg(feature = "wayland")]
    #[error("{0}")]
    Renderer(String),
    /// The Wayland connection failed while running.
    #[cfg(feature = "wayland")]
    #[error("the Wayland connection failed: {0}")]
    Connection(String),
}

#[cfg(test)]
mod tests;
