//! The window's frame: background, border and outline with rounded corners, and the clip
//! inside them that text is drawn in.

use std::f64::consts::{FRAC_PI_2, PI};

use cairo::{Context, FillRule, Operator};

use crate::tokens::look::Look;
use crate::{Error, Result};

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
        .map_err(|e| Error::Cairo(format!("background paint: {e}")))?;

    // Outer outline stroke.
    cr.set_line_width(4.0 * ow + 2.0 * bw);
    rounded_rectangle(cr, w, h, r);
    let c = cfg.outline_color;
    cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
    cr.stroke_preserve()
        .map_err(|e| Error::Cairo(format!("outline stroke: {e}")))?;

    // Border stroke.
    let c = cfg.border_color;
    cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
    cr.set_line_width(2.0 * ow + 2.0 * bw);
    cr.stroke_preserve()
        .map_err(|e| Error::Cairo(format!("border stroke: {e}")))?;

    // Inner outline stroke.
    let c = cfg.outline_color;
    cr.set_source_rgba(c.r as f64, c.g as f64, c.b as f64, c.a as f64);
    cr.set_line_width(2.0 * ow);
    cr.stroke_preserve()
        .map_err(|e| Error::Cairo(format!("inner outline stroke: {e}")))?;

    // Clear pixels outside rounded corners using EVEN_ODD fill rule.
    // The +1 prevents 1-pixel artifacts at certain fractional scale factors.
    cr.rectangle(0.0, 0.0, w + 1.0, h + 1.0);
    cr.set_source_rgba(0.0, 0.0, 0.0, 1.0);
    cr.save().map_err(|e| Error::Cairo(format!("save: {e}")))?;
    cr.set_fill_rule(FillRule::EvenOdd);
    cr.set_operator(Operator::Clear);
    cr.fill()
        .map_err(|e| Error::Cairo(format!("corner clear: {e}")))?;
    cr.restore()
        .map_err(|e| Error::Cairo(format!("restore: {e}")))?;

    cr.set_operator(Operator::Over);

    Ok(())
}

/// Apply the clip transform (border inset + optional padding + corner inset)
/// and return the clip rectangle `(clip_x, clip_y, clip_width, clip_height)`.
///
/// The context is left in a state where the current-transform-matrix (CTM)
/// origin is at the text drawing start, and a clip rectangle is active.
pub(crate) fn clip(cr: &Context, cfg: &Look, width: u32, height: u32) -> (u32, u32, u32, u32) {
    let mut w = width as f64;
    let mut h = height as f64;
    let bw = cfg.border_width as f64;
    let ow = cfg.outline_width as f64;

    // Translate inside the border+outline inset.
    let dx = 2.0 * ow + bw;
    cr.translate(dx, dx);
    w -= 2.0 * dx;
    h -= 2.0 * dx;

    // Optionally include padding in the clip region.
    if cfg.clip_to_padding {
        cr.translate(cfg.padding_left as f64, cfg.padding_top as f64);
        w -= (cfg.padding_left + cfg.padding_right) as f64;
        h -= (cfg.padding_top + cfg.padding_bottom) as f64;
    }

    // Further inset for rounded corner clearance.
    let inner_r = (cfg.corner_radius as f64 - dx).max(0.0);
    let corner_dx = (inner_r * (1.0 - 1.0 / std::f64::consts::SQRT_2)).ceil();
    cr.translate(corner_dx, corner_dx);
    w -= 2.0 * corner_dx;
    h -= 2.0 * corner_dx;

    cr.rectangle(0.0, 0.0, w, h);
    cr.clip();

    // Record clip rect position from the CTM.
    let mat = cr.matrix();
    let clip_x = mat.x0() as u32;
    let clip_y = mat.y0() as u32;
    let clip_w = w as u32;
    let clip_h = h as u32;

    // If padding is *not* part of the clip region, still translate past it
    // so text starts at the right place.
    if !cfg.clip_to_padding {
        cr.translate(cfg.padding_left as f64, cfg.padding_top as f64);
    }

    (clip_x, clip_y, clip_w, clip_h)
}

#[cfg(test)]
mod tests;
