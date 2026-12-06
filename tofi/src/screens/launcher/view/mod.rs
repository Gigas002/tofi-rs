//! Draws the launcher through a [`Painter`]: the design system, or a fake in tests.

use tofi_rs_gui_ui::molecules::launcher::Frame;

use super::{LauncherScreen, view_model};

#[cfg(test)]
mod tests;

/// What draws a frame: the design system's launcher in `app`, a fake in `testing`.
pub(crate) trait Painter {
    /// Draws `frame` into the next buffer, ready to be shown, and returns how many
    /// results fit.
    fn paint(&mut self, frame: &Frame<'_>) -> usize;
}

/// Draws `screen`, and remembers how many results fit, for paging.
pub(crate) fn draw(screen: &mut LauncherScreen, painter: &mut dyn Painter) {
    let drawn = painter.paint(&view_model::frame(&screen.entry));
    screen.entry.num_results_drawn = drawn;
}
