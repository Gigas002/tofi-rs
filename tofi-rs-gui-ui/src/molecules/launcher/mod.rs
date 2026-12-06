//! The launcher: the prompt, the input with its cursor, and the results, inside the frame.

// The workspace denies unsafe code; the launcher draws into the caller's memory through
// a raw pointer (DECISIONS.md).
#![allow(unsafe_code)]

pub(crate) mod paint;
#[cfg(test)]
mod tests;

use crate::Result;
use crate::atoms::frame;
use crate::canvas::Canvas;
use crate::tokens::color::Color;
use crate::tokens::look::{Directional, Look, ResolvedCursorTheme, ResolvedTextTheme};

/// What to draw: the launcher's state, as plain values.
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    /// The input.
    pub input: &'a str,
    /// The cursor's position in the input, in Unicode codepoints.
    pub cursor_position: usize,
    /// Every result; drawing starts at `first_result`.
    pub results: &'a [String],
    /// The first result shown.
    pub first_result: usize,
    /// The selected result, counted from `first_result`.
    pub selection: usize,
}

/// Where text may be drawn, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Clip {
    /// The left edge.
    pub x: u32,
    /// The top edge.
    pub y: u32,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
}

/// The launcher drawn on a [`Canvas`] in a [`Look`].
pub struct Launcher {
    canvas: Canvas,
    pub(crate) clip: Clip,
    pub(crate) look: Look,
    pub(crate) resolved_prompt_theme: ResolvedTextTheme,
    pub(crate) resolved_input_theme: ResolvedTextTheme,
    pub(crate) resolved_placeholder_theme: ResolvedTextTheme,
    pub(crate) resolved_default_result_theme: ResolvedTextTheme,
    pub(crate) resolved_alternate_result_theme: ResolvedTextTheme,
    pub(crate) resolved_selection_theme: ResolvedTextTheme,
    pub(crate) resolved_cursor: ResolvedCursorTheme,
    pub(crate) pango: paint::PangoBackend,
}

impl Launcher {
    /// The launcher over `data`, two frames of `width × height` physical pixels at
    /// `scale_numerator / 120`, whose logical size is `logical`. The frame is drawn into
    /// both, and an empty launcher into the first.
    ///
    /// # Errors
    ///
    /// When Cairo cannot draw into the memory, or Pango cannot load the font.
    ///
    /// # Safety
    ///
    /// As [`Canvas::new`]: `data` must point to at least `width × height × 4 × 2` bytes
    /// that stay valid, writable and not otherwise aliased for the launcher's whole life.
    pub unsafe fn new(
        data: *mut u8,
        width: u32,
        height: u32,
        scale_numerator: u32,
        logical: (u32, u32),
        look: Look,
    ) -> Result<Self> {
        // The messages keep their pre-crate names: logs are part of the interface.
        tracing::debug!(
            "Entry::new {width}×{height} physical, scale={:.4}",
            scale_numerator as f64 / 120.0
        );
        // SAFETY: the caller's guarantee, passed on.
        let canvas = unsafe { Canvas::new(data, width, height, scale_numerator) }?;
        let (logical_width, logical_height) = logical;

        // ── Draw static background + border on both frames ───────────────────
        // C draws only on cairo[0] in entry_init, deferring the memcpy to
        // cairo[1] until just after the first frame is shown.  We draw on both
        // frames here to avoid the deferred-copy complexity; the result is
        // identical.
        let [cr0, cr1] = canvas.contexts();
        for cr in [cr0, cr1] {
            frame::paint(cr, &look, logical_width, logical_height)?;
        }

        // ── Build clip transform on context[0], then mirror to context[1] ────
        // Returns the clip rect and the final translation applied inside the
        // clip so that text draws in the padded area.
        let (x, y, clip_width, clip_height) =
            frame::clip(cr0, &look, logical_width, logical_height);
        frame::clip(cr1, &look, logical_width, logical_height);

        // ── Resolve text themes against global defaults ──────────────────────
        let transparent = Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
        let default_fg = look.foreground_color;
        let default_bg = look.background_color;

        let default_fallback = ResolvedTextTheme {
            foreground_color: default_fg,
            background_color: transparent,
            padding: Directional::default(),
            background_corner_radius: 0,
        };

        let resolved_prompt_theme = look.prompt_theme.resolve(&default_fallback);
        let resolved_input_theme = look.input_theme.resolve(&default_fallback);
        let resolved_placeholder_theme = look.placeholder_theme.resolve(&default_fallback);
        let resolved_default_result_theme = look.default_result_theme.resolve(&default_fallback);
        // alternate_result inherits from default_result.
        let alt_fallback = resolved_default_result_theme;
        let resolved_alternate_result_theme = look.alternate_result_theme.resolve(&alt_fallback);
        let resolved_selection_theme = look.selection_theme.resolve(&default_fallback);

        // ── Initialise Pango backend ─────────────────────────────────────────
        let (pango, resolved_cursor) =
            paint::PangoBackend::init(cr0, &look, &resolved_input_theme, default_bg)?;

        let mut launcher = Self {
            canvas,
            clip: Clip {
                x,
                y,
                width: clip_width,
                height: clip_height,
            },
            look,
            resolved_prompt_theme,
            resolved_input_theme,
            resolved_placeholder_theme,
            resolved_default_result_theme,
            resolved_alternate_result_theme,
            resolved_selection_theme,
            resolved_cursor,
            pango,
        };

        // The initial, empty launcher, over the frame just drawn.
        let empty = Frame {
            input: "",
            cursor_position: 0,
            results: &[],
            first_result: 0,
            selection: 0,
        };
        launcher.paint(&empty);
        launcher.canvas.flip();

        Ok(launcher)
    }

    /// Draws `frame` into the next frame, and returns how many results fit.
    pub fn draw(&mut self, frame: &Frame<'_>) -> usize {
        tracing::debug!("Entry::update");
        let cr = self.canvas.context();
        // Clear the interior with background color.
        let c = self.look.background_color;
        cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
        cr.save().unwrap_or_default();
        cr.set_operator(cairo::Operator::Source);
        cr.paint().unwrap_or_default();
        cr.restore().unwrap_or_default();
        let drawn = self.paint(frame);
        self.canvas.flip();
        drawn
    }

    /// Writes pending drawing to the memory.
    pub fn flush(&self) {
        self.canvas.flush();
    }

    /// The frame drawn last, ready to be shown: 0 or 1.
    pub fn ready_index(&self) -> usize {
        self.canvas.ready_index()
    }

    /// Where text may be drawn, in physical pixels.
    pub fn clip(&self) -> Clip {
        self.clip
    }

    /// The look, fixed at creation.
    pub fn look(&self) -> &Look {
        &self.look
    }

    /// Draws the text of `frame` into the next frame, and returns how many results fit.
    fn paint(&self, frame: &Frame<'_>) -> usize {
        // Clone the Context (GObject refcount — zero-cost for the surface).
        let cr = self.canvas.context().clone();
        paint::update(&cr, self, frame)
    }
}
