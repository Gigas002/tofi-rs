//! The window's frame: background, border and outline with rounded corners, and the clip
//! inside them that text is drawn in.

use std::f64::consts::{FRAC_PI_2, PI};

use cairo::{Context, FillRule, Operator};

use tofi_rs_gui_ui::layout::clip_geometry;
use tofi_rs_gui_ui::tokens::look::Look;
use tofi_rs_gui_ui::{Error, Result};

// ── Drawing helpers ───────────────────────────────────────────────────────────

/// Draw a rounded rectangle path.
///
/// When `r == 0` the result is a plain rectangle.
pub(crate) fn rounded_rectangle(cr: &Context, width: f64, height: f64, r: f64) {
    cr.new_path();
    if r <= 0.0 {
        cr.rectangle(0.0, 0.0, width, height);
        return;
    }
    // Top-left
    cr.arc(r, r, r, -PI, -FRAC_PI_2);
    // Top-right
    cr.arc(width - r, r, r, -FRAC_PI_2, 0.0);
    // Bottom-right
    cr.arc(width - r, height - r, r, 0.0, FRAC_PI_2);
    // Bottom-left
    cr.arc(r, height - r, r, FRAC_PI_2, PI);
    cr.close_path();
}

/// Paint background + border + outline, and clear pixel artifacts outside
/// rounded corners.
pub(crate) fn paint(cr: &Context, cfg: &Look, width: u32, height: u32) -> Result<()> {
    let (w, h) = (width as f64, height as f64);
    let r = cfg.corner_radius as f64;
    let bw = cfg.border_width as f64;
    let ow = cfg.outline_width as f64;

    // Fill with background color.
    let c = cfg.background_color;
    cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
    cr.set_operator(Operator::Source);
    cr.paint()
        .map_err(|e| Error::Render(format!("background paint: {e}")))?;

    // Outer outline stroke.
    cr.set_line_width(4.0 * ow + 2.0 * bw);
    rounded_rectangle(cr, w, h, r);
    let c = cfg.outline_color;
    cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
    cr.stroke_preserve()
        .map_err(|e| Error::Render(format!("outline stroke: {e}")))?;

    // Border stroke.
    let c = cfg.border_color;
    cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
    cr.set_line_width(2.0 * ow + 2.0 * bw);
    cr.stroke_preserve()
        .map_err(|e| Error::Render(format!("border stroke: {e}")))?;

    // Inner outline stroke.
    let c = cfg.outline_color;
    cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
    cr.set_line_width(2.0 * ow);
    cr.stroke_preserve()
        .map_err(|e| Error::Render(format!("inner outline stroke: {e}")))?;

    // Clear pixels outside rounded corners using EVEN_ODD fill rule.
    // The +1 prevents 1-pixel artifacts at certain fractional scale factors.
    cr.rectangle(0.0, 0.0, w + 1.0, h + 1.0);
    cr.set_source_rgba(0.0, 0.0, 0.0, 1.0);
    cr.save().map_err(|e| Error::Render(format!("save: {e}")))?;
    cr.set_fill_rule(FillRule::EvenOdd);
    cr.set_operator(Operator::Clear);
    cr.fill()
        .map_err(|e| Error::Render(format!("corner clear: {e}")))?;
    cr.restore()
        .map_err(|e| Error::Render(format!("restore: {e}")))?;

    cr.set_operator(Operator::Over);

    Ok(())
}

/// Apply the clip transform (border inset + optional padding + corner inset)
/// and return the clip rectangle `(clip_x, clip_y, clip_width, clip_height)`.
///
/// The context is left in a state where the current-transform-matrix (CTM)
/// origin is at the text drawing start, and a clip rectangle is active.
pub(crate) fn clip(cr: &Context, cfg: &Look, width: u32, height: u32) -> (u32, u32, u32, u32) {
    let g = clip_geometry(cfg, width, height);
    cr.translate(g.clip_x, g.clip_y);
    cr.rectangle(0.0, 0.0, g.clip_width, g.clip_height);
    cr.clip();

    let clip = g.clip();

    // If padding is *not* part of the clip region, still translate past it
    // so text starts at the right place.
    let pad_dx = g.text_x - g.clip_x;
    let pad_dy = g.text_y - g.clip_y;
    if pad_dx != 0.0 || pad_dy != 0.0 {
        cr.translate(pad_dx, pad_dy);
    }

    (clip.x, clip.y, clip.width, clip.height)
}

#[cfg(test)]
mod tests;
