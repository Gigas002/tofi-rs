//! tofi-rs's platform: the Wayland connection. It binds the globals, creates the
//! layer surface and its shared-memory buffers at the output's scale, tracks the keyboard
//! (keymap, modifiers, repeat) and the clipboard, and gives the frontend key presses and
//! pasted text as plain [`Event`]s. It knows nothing of entries, results or the look.

pub mod error;
pub mod evdev;
pub mod keyboard;
pub mod output;
pub mod scale;
pub mod shm;
pub mod state;
pub mod surface;

#[cfg(feature = "clipboard")]
pub mod clipboard;

pub use error::{Error, Result};
pub use output::OutputInfo;
#[cfg(feature = "clipboard")]
pub use state::read_clipboard;
pub use state::{Anchor, Event, EventQueue, OutputTransform, WaylandState, connect, press};
