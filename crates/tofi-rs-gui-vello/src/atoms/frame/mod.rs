//! The window's frame: background, border and outline with rounded corners, and the clip
//! inside them that text is drawn in.

use vello_cpu::RenderContext;
use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::kurbo::{BezPath, Rect, RoundedRect, Shape as _};
use vello_cpu::peniko::Fill;

use tofi_rs_gui_ui::layout::{ClipGeometry, clip_geometry};
use tofi_rs_gui_ui::tokens::color::Color;
use tofi_rs_gui_ui::tokens::look::Look;

#[cfg(test)]
mod tests;

/// Convert a design-system [`Color`] to a `vello_cpu` sRGB alpha colour.
pub(crate) fn to_vello_color(c: Color) -> AlphaColor<Srgb> {
    AlphaColor::<Srgb>::new([c.r, c.g, c.b, c.a])
}

/// Build a rounded rectangle path at `(x, y)` with size `width × height` and corner radius `r`.
pub(crate) fn rounded_rect_path(x: f64, y: f64, width: f64, height: f64, r: f64) -> BezPath {
    let w = width.max(0.0);
    let h = height.max(0.0);
    let clamped_r = r.max(0.0).min(w * 0.5).min(h * 0.5);
    RoundedRect::new(x, y, x + w, y + h, clamped_r).to_path(0.1)
}

/// Build an inset rounded rectangle path inside `0..width × 0..height`.
fn inset_rounded_rect(width: f64, height: f64, radius: f64, inset: f64) -> BezPath {
    let w = (width - 2.0 * inset).max(0.0);
    let h = (height - 2.0 * inset).max(0.0);
    let r = (radius - inset).max(0.0);
    rounded_rect_path(inset, inset, w, h, r)
}

/// Build an even-odd ring between `outer_inset` and `inner_inset`.
fn ring_path(width: f64, height: f64, radius: f64, outer_inset: f64, inner_inset: f64) -> BezPath {
    let mut path = inset_rounded_rect(width, height, radius, outer_inset);
    path.extend(inset_rounded_rect(width, height, radius, inner_inset));
    path
}

/// Paint background + outer outline + border + inner outline with rounded corners.
///
/// Pixels outside the rounded corners remain completely transparent.
pub(crate) fn paint(ctx: &mut RenderContext, cfg: &Look, width: u32, height: u32) {
    let w = f64::from(width);
    let h = f64::from(height);
    let r = f64::from(cfg.corner_radius);
    let bw = f64::from(cfg.border_width);
    let ow = f64::from(cfg.outline_width);

    if ow == 0.0 && bw == 0.0 {
        if cfg.background_color.a > 0.0 {
            ctx.set_fill_rule(Fill::NonZero);
            ctx.set_paint(to_vello_color(cfg.background_color));
            if r <= 0.0 {
                ctx.fill_rect(&Rect::new(0.0, 0.0, w, h));
            } else {
                ctx.fill_path(&inset_rounded_rect(w, h, r, 0.0));
            }
        }
        return;
    }

    let all_opaque = (ow == 0.0 || cfg.outline_color.a >= 1.0)
        && (bw == 0.0 || cfg.border_color.a >= 1.0)
        && cfg.background_color.a >= 1.0;

    if all_opaque {
        // Draw nested filled rounded rects from outside in so adjacent bands never show
        // antialiasing hairline seams along rounded corners.
        ctx.set_fill_rule(Fill::NonZero);
        if ow > 0.0 {
            ctx.set_paint(to_vello_color(cfg.outline_color));
            ctx.fill_path(&inset_rounded_rect(w, h, r, 0.0));
        }
        if bw > 0.0 {
            ctx.set_paint(to_vello_color(cfg.border_color));
            ctx.fill_path(&inset_rounded_rect(w, h, r, ow));
        }
        if ow > 0.0 {
            ctx.set_paint(to_vello_color(cfg.outline_color));
            ctx.fill_path(&inset_rounded_rect(w, h, r, ow + bw));
        }
        ctx.set_paint(to_vello_color(cfg.background_color));
        ctx.fill_path(&inset_rounded_rect(w, h, r, 2.0 * ow + bw));
    } else {
        // Non-overlapping even-odd rings prevent translucent bands from double-blending
        // over each other.
        ctx.set_fill_rule(Fill::EvenOdd);
        if ow > 0.0 && cfg.outline_color.a > 0.0 {
            ctx.set_paint(to_vello_color(cfg.outline_color));
            ctx.fill_path(&ring_path(w, h, r, 0.0, ow));
        }
        if bw > 0.0 && cfg.border_color.a > 0.0 {
            ctx.set_paint(to_vello_color(cfg.border_color));
            ctx.fill_path(&ring_path(w, h, r, ow, ow + bw));
        }
        if ow > 0.0 && cfg.outline_color.a > 0.0 {
            ctx.set_paint(to_vello_color(cfg.outline_color));
            ctx.fill_path(&ring_path(w, h, r, ow + bw, 2.0 * ow + bw));
        }
        ctx.set_fill_rule(Fill::NonZero);
        if cfg.background_color.a > 0.0 {
            ctx.set_paint(to_vello_color(cfg.background_color));
            ctx.fill_path(&inset_rounded_rect(w, h, r, 2.0 * ow + bw));
        }
    }
}

/// Push the clip rectangle for text drawing onto `ctx` and return the computed
/// [`ClipGeometry`]. Caller must pop the clip when done.
pub(crate) fn push_clip(
    ctx: &mut RenderContext,
    cfg: &Look,
    width: u32,
    height: u32,
) -> ClipGeometry {
    let g = clip_geometry(cfg, width, height);
    ctx.push_clip_rect(&Rect::new(
        g.clip_x,
        g.clip_y,
        g.clip_x + g.clip_width,
        g.clip_y + g.clip_height,
    ));
    g
}
