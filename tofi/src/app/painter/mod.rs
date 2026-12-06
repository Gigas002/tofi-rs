//! The real [`Painter`]: the design system's launcher, drawing into the window's buffers.

use tofi_rs_gui_ui::molecules::launcher::{Frame, Launcher};

use crate::screens::launcher::view::Painter;

impl Painter for Launcher {
    fn paint(&mut self, frame: &Frame<'_>) -> usize {
        let drawn = self.draw(frame);
        self.flush();
        drawn
    }
}
