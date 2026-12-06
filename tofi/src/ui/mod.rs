//! The loop over its ports: it hands the platform's events to the launcher, draws it when
//! it changed, and ends when something is chosen or the launcher is closed. Each port has
//! a real implementation in `app` and a fake in `testing`.

use tofi_rs_wayland::Event;

use crate::error::RunError;
use crate::screens::launcher::keys::Effect;
use crate::screens::launcher::view::{self, Painter};
use crate::screens::launcher::{Choice, LauncherScreen};

#[cfg(test)]
mod tests;

/// The window and the keyboard: what the user does, and showing what was drawn.
pub(crate) trait Platform {
    /// Sends what is queued, waits until something happens (or a held key repeats), and
    /// hands out the events since the last call, oldest first.
    ///
    /// # Errors
    ///
    /// When the connection fails; the loop ends with it.
    fn wait(&mut self) -> Result<Vec<Event>, RunError>;
    /// Whether the compositor closed the window.
    fn closed(&self) -> bool;
    /// Starts reading the clipboard; its text arrives as events.
    fn begin_paste(&mut self);
    /// Shows the frame drawn last.
    ///
    /// # Errors
    ///
    /// When the frame cannot be handed over.
    fn present(&mut self) -> Result<(), RunError>;
}

/// Runs the launcher until the user chooses (`Some`) or cancels (`None`).
///
/// # Errors
///
/// When the platform fails.
pub(crate) fn run(
    screen: &mut LauncherScreen,
    platform: &mut dyn Platform,
    painter: &mut dyn Painter,
) -> Result<Option<Choice>, RunError> {
    loop {
        for event in platform.wait()? {
            if screen.apply(&event) == Effect::Paste {
                platform.begin_paste();
            }
            if screen.close {
                break;
            }
            // Enter chooses from the list as typed so far, keys before it in the batch
            // included (fast typing arrives in one batch), and before any after it.
            if screen.submit {
                tracing::debug!("user submitted");
                screen.refilter();
                if let Some(choice) = screen.take_choice() {
                    return Ok(Some(choice));
                }
            }
        }

        if platform.closed() || screen.close {
            tracing::debug!("user cancelled");
            return Ok(None);
        }

        if screen.redraw {
            screen.redraw = false;
            screen.refilter();
            view::draw(screen, painter);
            platform.present()?;
        }
    }
}
