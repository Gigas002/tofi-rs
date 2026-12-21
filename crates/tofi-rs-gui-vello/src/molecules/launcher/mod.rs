//! The launcher: the prompt, the input with its cursor, and the results, inside the frame,
//! rendered with `vello_cpu` and Parley.

// The workspace denies unsafe code; the launcher draws into the caller's memory through
// a raw pointer (DECISIONS.md).
#![allow(unsafe_code)]

pub(crate) mod font;
pub(crate) mod paint;
#[cfg(test)]
mod tests;

use vello_cpu::kurbo::Affine;

use tofi_rs_gui_ui::Result;
pub use tofi_rs_gui_ui::layout::{Clip, Frame};
use tofi_rs_gui_ui::layout::{ClipGeometry, clip_geometry};
use tofi_rs_gui_ui::tokens::look::{Look, ResolvedCursorTheme, ResolvedThemes};

use crate::atoms::frame;
use crate::canvas::Canvas;

/// The launcher drawn on a [`Canvas`] in a [`Look`] using `vello_cpu` and Parley.
pub struct Launcher {
    canvas: Canvas,
    logical_width: u32,
    logical_height: u32,
    geom: ClipGeometry,
    clip: Clip,
    look: Look,
    themes: ResolvedThemes,
    resolved_cursor: ResolvedCursorTheme,
    parley: paint::ParleyBackend,
}

impl Launcher {
    /// The launcher over `data`, two frames of `width × height` physical pixels at
    /// `scale_numerator / 120`, whose logical size is `logical`. Draws an empty launcher
    /// into the initial frame and mirrors it to the second frame.
    ///
    /// # Errors
    ///
    /// When the buffer dimensions or pointer are invalid.
    ///
    /// # Safety
    ///
    /// As [`Canvas::new`]: `data` must point to at least `width × height × 4 × 2` bytes
    /// that stay valid, writable, and not otherwise aliased for the launcher's whole life.
    pub unsafe fn new(
        data: *mut u8,
        width: u32,
        height: u32,
        scale_numerator: u32,
        logical: (u32, u32),
        look: Look,
    ) -> Result<Self> {
        // Keep log wording consistent with the Cairo backend (tested by live tests).
        tracing::debug!(
            "Entry::new {width}×{height} physical, scale={:.4}",
            f64::from(scale_numerator) / 120.0
        );
        // SAFETY: the caller's guarantee, passed on.
        let canvas = unsafe { Canvas::new(data, width, height, scale_numerator) }?;
        let (logical_width, logical_height) = logical;
        let geom = clip_geometry(&look, logical_width, logical_height);
        let clip = geom.clip();

        let themes = ResolvedThemes::from_look(&look);
        let (parley, resolved_cursor) =
            paint::ParleyBackend::init(&look, &themes.input, look.background_color)?;

        let mut launcher = Self {
            canvas,
            logical_width,
            logical_height,
            geom,
            clip,
            look,
            themes,
            resolved_cursor,
            parley,
        };

        let empty = Frame {
            input: "",
            cursor_position: 0,
            results: &[],
            first_result: 0,
            selection: 0,
        };
        launcher.draw(&empty);
        launcher.canvas.copy_ready_to_back();

        Ok(launcher)
    }

    /// Draws `frame` into the next frame, and returns how many results fit.
    pub fn draw(&mut self, frame: &Frame<'_>) -> usize {
        tracing::debug!("Entry::update");
        let base_scale = Affine::scale(self.canvas.scale());
        let look = &self.look;
        let themes = &self.themes;
        let cursor = &self.resolved_cursor;
        let parley = &mut self.parley;
        let logical_w = self.logical_width;
        let logical_h = self.logical_height;
        let geom = self.geom;

        self.canvas.render(|ctx, resources| {
            frame::paint(ctx, look, logical_w, logical_h);
            let _ = frame::push_clip(ctx, look, logical_w, logical_h);
            let drawn = paint::update(
                ctx, resources, parley, look, themes, cursor, geom, base_scale, frame,
            );
            ctx.pop_clip();
            drawn
        })
    }

    /// Writes pending drawing to the memory.
    pub fn flush(&self) {
        self.canvas.flush();
    }

    /// The frame drawn last, ready to be shown: 0 or 1.
    pub fn ready_index(&self) -> usize {
        self.canvas.ready_index()
    }

    /// Where text may be drawn, in logical pixels.
    pub fn clip(&self) -> Clip {
        self.clip
    }

    /// The look, fixed at creation.
    pub fn look(&self) -> &Look {
        &self.look
    }
}
