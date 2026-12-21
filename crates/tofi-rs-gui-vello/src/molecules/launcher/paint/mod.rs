//! Parley text layout and `vello_cpu` drawing of the launcher's text, for
//! [`super::Launcher`].
//!
//! Implements: prompt, input field (placeholder, hidden input, Bar/Block/Underscore
//! cursor), result list (vertical and horizontal, fixed count and auto-fit overflow),
//! per-element backgrounds with negative fill-to-edge padding and corner radius, and
//! selection match highlighting. All drawing uses **logical** pixel coordinates; the
//! `vello_cpu` scene scale transform handles physical-pixel mapping and physical-scale
//! glyph hinting.

use std::borrow::Cow;

use parley::{
    Affinity, Cursor, FontContext, FontFeatures, FontVariations, Layout, LayoutContext,
    PositionedLayoutItem, StyleProperty, WhiteSpaceCollapse,
};
use vello_cpu::kurbo::Affine;
use vello_cpu::peniko::Fill;
use vello_cpu::{Glyph, RenderContext, Resources};

use tofi_rs_gui_ui::Result;
use tofi_rs_gui_ui::layout::{Clip, ClipGeometry, Frame, find_match_position};
use tofi_rs_gui_ui::tokens::color::Color;
use tofi_rs_gui_ui::tokens::look::{
    CursorStyle, Look, ResolvedCursorTheme, ResolvedTextTheme, ResolvedThemes,
};

use super::font::FontSpec;
use crate::atoms::frame::{rounded_rect_path, to_vello_color};

#[cfg(test)]
mod tests;

/// Parley brush storing a design-system [`Color`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextBrush(pub(crate) Color);

impl Default for TextBrush {
    fn default() -> Self {
        Self(Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
            a: 1.0,
        })
    }
}

/// Parley state held by [`super::Launcher`] for its whole life.
pub(crate) struct ParleyBackend {
    font_cx: FontContext,
    layout_cx: LayoutContext<TextBrush>,
    pub(crate) font: FontSpec,
    pub(crate) default_line_height: f64,
}

impl ParleyBackend {
    /// Initialise the Parley font/layout contexts, parse font settings, and compute
    /// cursor and default line metrics.
    pub(crate) fn init(
        look: &Look,
        resolved_input: &ResolvedTextTheme,
        default_bg: Color,
    ) -> Result<(Self, ResolvedCursorTheme)> {
        let mut font_cx = FontContext::new();
        let mut layout_cx = LayoutContext::new();
        let font = FontSpec::from_look(
            &mut font_cx,
            &look.font_name,
            look.font_size,
            &look.font_features,
            &look.font_variations,
        );

        let probe = build_layout(
            &mut font_cx,
            &mut layout_cx,
            &font,
            "m",
            resolved_input.foreground_color,
            None,
        );

        let em_width = {
            let w = f64::from(probe.full_width());
            if w > 0.0 {
                w
            } else {
                f64::from(font.font_size_px) * 0.6
            }
        };

        let (default_line_height, underline_depth, font_underline_thickness) = probe
            .lines()
            .next()
            .map(|line| {
                let lh = f64::from(line.metrics().line_height);
                let run_metrics = line.runs().next().map(|r| *r.font_metrics());
                let (ul_depth, ul_thick) = match run_metrics {
                    Some(fm) => {
                        let depth = f64::from(fm.ascent - fm.underline_offset).max(0.0);
                        let thick = (fm.underline_size.round() as u32).max(1);
                        (depth, thick)
                    }
                    None => (f64::from(line.metrics().baseline) + 2.0, 2),
                };
                (lh, ul_depth, ul_thick)
            })
            .unwrap_or_else(|| {
                let lh = f64::from(font.font_size_px) * 1.2;
                (lh, f64::from(font.font_size_px), 2)
            });

        let thickness = match look.cursor_theme.thickness {
            Some(t) => t,
            None => {
                if look.cursor_theme.style == CursorStyle::Underscore {
                    font_underline_thickness
                } else {
                    2
                }
            }
        };

        let resolved_cursor = ResolvedCursorTheme {
            color: look
                .cursor_theme
                .color
                .unwrap_or(resolved_input.foreground_color),
            text_color: look.cursor_theme.text_color.unwrap_or(default_bg),
            style: look.cursor_theme.style,
            corner_radius: look.cursor_theme.corner_radius,
            thickness,
            underline_depth,
            em_width,
            show: look.cursor_theme.show,
        };

        tracing::debug!(
            "ParleyBackend::init font={:?} em_width={em_width:.2} underline_depth={underline_depth:.2}",
            look.font_name,
        );

        Ok((
            Self {
                font_cx,
                layout_cx,
                font,
                default_line_height,
            },
            resolved_cursor,
        ))
    }

    /// Shape and lay out single-line `text` using the configured font.
    pub(crate) fn layout_text(
        &mut self,
        text: &str,
        color: Color,
        highlight: Option<(usize, usize, Color)>,
    ) -> Layout<TextBrush> {
        build_layout(
            &mut self.font_cx,
            &mut self.layout_cx,
            &self.font,
            text,
            color,
            highlight,
        )
    }
}

/// Build a single-line Parley [`Layout`] for `text` with optional highlighted byte range.
fn build_layout(
    font_cx: &mut FontContext,
    layout_cx: &mut LayoutContext<TextBrush>,
    font: &FontSpec,
    text: &str,
    color: Color,
    highlight: Option<(usize, usize, Color)>,
) -> Layout<TextBrush> {
    let mut builder = layout_cx.ranged_builder(font_cx, text, 1.0, true);
    builder.push_default(StyleProperty::FontFamily(font.family()));
    builder.push_default(StyleProperty::FontSize(font.font_size_px));
    builder.push_default(StyleProperty::FontWeight(font.weight));
    builder.push_default(StyleProperty::FontStyle(font.style));
    builder.push_default(StyleProperty::FontWidth(font.width));
    builder.push_default(StyleProperty::WhiteSpaceCollapse(
        WhiteSpaceCollapse::Preserve,
    ));
    builder.push_default(StyleProperty::Brush(TextBrush(color)));
    if !font.features.is_empty() {
        builder.push_default(StyleProperty::FontFeatures(FontFeatures::List(
            Cow::Borrowed(&font.features),
        )));
    }
    if !font.variations.is_empty() {
        builder.push_default(StyleProperty::FontVariations(FontVariations::List(
            Cow::Borrowed(&font.variations),
        )));
    }
    if let Some((start, end, hl_color)) = highlight
        && start < end
        && end <= text.len()
    {
        builder.push(StyleProperty::Brush(TextBrush(hl_color)), start..end);
    }

    let mut layout = builder.build(text);
    // Single-line layout: no wrapping.
    layout.break_all_lines(None);
    layout
}

/// Logical dimensions of a laid-out line.
#[derive(Clone, Copy)]
struct Extents {
    width: f64,
    height: f64,
}

fn layout_extents(layout: &Layout<TextBrush>, default_line_height: f64) -> Extents {
    let width = f64::from(layout.full_width());
    let height = layout
        .lines()
        .next()
        .map(|l| f64::from(l.metrics().line_height))
        .filter(|&h| h > 0.0)
        .unwrap_or(default_line_height);
    Extents { width, height }
}

/// Draw a shaped Parley layout at logical coordinates `(x, y)` on `ctx`.
///
/// If `color_override` is `Some`, every glyph run uses that colour instead of the run's
/// brush (used for inverted text inside a block cursor).
#[allow(clippy::too_many_arguments)]
fn draw_layout(
    ctx: &mut RenderContext,
    resources: &mut Resources,
    layout: &Layout<TextBrush>,
    base_scale: Affine,
    x: f64,
    y: f64,
    hint: bool,
    color_override: Option<Color>,
) {
    let run_transform = base_scale * Affine::translate((x, y));
    for line in layout.lines() {
        for item in line.items() {
            if let PositionedLayoutItem::GlyphRun(glyph_run) = item {
                let run = glyph_run.run();
                let color = color_override.unwrap_or(glyph_run.style().brush.0);
                if color.a <= 0.0 {
                    continue;
                }
                ctx.set_transform(run_transform);
                ctx.set_paint(to_vello_color(color));

                let norm_coords: Vec<i16> = run
                    .normalized_coords()
                    .iter()
                    .map(|c| c.to_bits())
                    .collect();

                let mut builder = ctx
                    .glyph_run(resources, run.font())
                    .font_size(run.font_size())
                    .hint(hint)
                    .normalized_coords(&norm_coords);
                if let Some(angle) = run.synthesis().skew() {
                    builder = builder
                        .glyph_transform(Affine::skew(f64::from(angle.to_radians().tan()), 0.0));
                }
                let _ = builder.fill_glyphs(glyph_run.positioned_glyphs().map(|g| Glyph {
                    id: g.id,
                    x: g.x,
                    y: g.y,
                }));
            }
        }
    }
    ctx.set_transform(base_scale);
}

/// Paint a themed background rounded rectangle around a text element at `(x, y)` of size
/// `(width, height)`. Negative paddings fill to the corresponding edge of `clip`.
#[allow(clippy::too_many_arguments)]
fn draw_themed_background(
    ctx: &mut RenderContext,
    base_scale: Affine,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    theme: &ResolvedTextTheme,
    clip: Option<Clip>,
) {
    if theme.background_color.a <= 0.0 {
        return;
    }

    let padding = theme.padding;
    let mut pad_left = f64::from(padding.left);
    let mut pad_right = f64::from(padding.right);
    let mut pad_top = f64::from(padding.top);
    let mut pad_bottom = f64::from(padding.bottom);

    if let Some(clip) = clip {
        let base_x = x - f64::from(clip.x);
        let base_y = y - f64::from(clip.y);
        if pad_left < 0.0 {
            pad_left = base_x;
        }
        if pad_right < 0.0 {
            pad_right = f64::from(clip.width) - width - base_x;
        }
        if pad_top < 0.0 {
            pad_top = base_y;
        }
        if pad_bottom < 0.0 {
            pad_bottom = f64::from(clip.height) - height - base_y;
        }
    }

    let rx = (x - pad_left).floor();
    let ry = y - pad_top;
    let rw = (width + pad_left + pad_right).ceil();
    let rh = (height + pad_top + pad_bottom).ceil();
    if rw <= 0.0 || rh <= 0.0 {
        return;
    }

    ctx.set_transform(base_scale);
    ctx.set_fill_rule(Fill::NonZero);
    ctx.set_paint(to_vello_color(theme.background_color));
    ctx.fill_path(&rounded_rect_path(
        rx,
        ry,
        rw,
        rh,
        f64::from(theme.background_corner_radius),
    ));
}

/// Render all launcher text elements (prompt, input/placeholder + cursor, results) inside
/// the active clip region, returning how many results fit.
#[allow(clippy::too_many_arguments)]
pub(crate) fn update(
    ctx: &mut RenderContext,
    resources: &mut Resources,
    parley: &mut ParleyBackend,
    look: &Look,
    themes: &ResolvedThemes,
    cursor: &ResolvedCursorTheme,
    geom: ClipGeometry,
    base_scale: Affine,
    frame: &Frame<'_>,
) -> usize {
    let clip = geom.clip();
    let hint = look.hint_font;
    let default_lh = parley.default_line_height;

    let mut cur_x = geom.text_x;
    let mut cur_y = geom.text_y;

    // ── Prompt ───────────────────────────────────────────────────────────────
    let prompt_layout = parley.layout_text(&look.prompt_text, themes.prompt.foreground_color, None);
    let prompt_ext = layout_extents(&prompt_layout, default_lh);
    draw_themed_background(
        ctx,
        base_scale,
        cur_x,
        cur_y,
        prompt_ext.width,
        prompt_ext.height,
        &themes.prompt,
        Some(clip),
    );
    draw_layout(
        ctx,
        resources,
        &prompt_layout,
        base_scale,
        cur_x,
        cur_y,
        hint,
        None,
    );
    cur_x += prompt_ext.width + f64::from(look.prompt_padding);

    // ── Input / Placeholder + Cursor ─────────────────────────────────────────
    let hidden_buf: String;
    let (input_text, input_theme, cursor_pos) = if frame.input.is_empty() {
        (look.placeholder_text.as_str(), &themes.placeholder, 0usize)
    } else if look.hide_input {
        let n = frame.input.chars().count();
        hidden_buf = look.hidden_character.repeat(n);
        (hidden_buf.as_str(), &themes.input, frame.cursor_position)
    } else {
        (frame.input, &themes.input, frame.cursor_position)
    };

    let input_char_len = input_text.chars().count();
    let clamped_cursor = cursor_pos.min(input_char_len);
    let input_layout = parley.layout_text(input_text, input_theme.foreground_color, None);
    let mut last_ext = layout_extents(&input_layout, default_lh);

    let extra_cursor_advance = if cursor.show && clamped_cursor == input_char_len {
        match cursor.style {
            CursorStyle::Bar => f64::from(cursor.thickness),
            CursorStyle::Block | CursorStyle::Underscore => cursor.em_width,
        }
    } else {
        0.0
    };

    draw_themed_background(
        ctx,
        base_scale,
        cur_x,
        cur_y,
        last_ext.width + extra_cursor_advance,
        last_ext.height,
        input_theme,
        None,
    );
    draw_layout(
        ctx,
        resources,
        &input_layout,
        base_scale,
        cur_x,
        cur_y,
        hint,
        None,
    );

    if cursor.show {
        let (cursor_x, cursor_width) = if clamped_cursor == input_char_len {
            (last_ext.width, cursor.em_width)
        } else {
            let start_byte = input_text
                .char_indices()
                .nth(clamped_cursor)
                .map(|(bi, _)| bi)
                .unwrap_or(input_text.len());
            let end_byte = input_text[start_byte..]
                .char_indices()
                .nth(1)
                .map(|(off, _)| start_byte + off)
                .unwrap_or(input_text.len());

            let start_box =
                Cursor::from_byte_index(&input_layout, start_byte, Affinity::Downstream)
                    .geometry(&input_layout, 0.0);
            let end_box = Cursor::from_byte_index(&input_layout, end_byte, Affinity::Downstream)
                .geometry(&input_layout, 0.0);
            let cx = start_box.x0;
            let cw = (end_box.x0 - start_box.x0).abs().max(1.0);
            (cx, cw)
        };

        let cx = cur_x + cursor_x;
        let radius = f64::from(cursor.corner_radius);
        ctx.set_transform(base_scale);
        ctx.set_fill_rule(Fill::NonZero);
        ctx.set_paint(to_vello_color(cursor.color));

        match cursor.style {
            CursorStyle::Bar => {
                ctx.fill_path(&rounded_rect_path(
                    cx,
                    cur_y,
                    f64::from(cursor.thickness),
                    last_ext.height,
                    radius,
                ));
            }
            CursorStyle::Block => {
                let block = rounded_rect_path(cx, cur_y, cursor_width, last_ext.height, radius);
                ctx.fill_path(&block);
                ctx.push_clip_path(&block);
                draw_layout(
                    ctx,
                    resources,
                    &input_layout,
                    base_scale,
                    cur_x,
                    cur_y,
                    hint,
                    Some(cursor.text_color),
                );
                ctx.pop_clip();
            }
            CursorStyle::Underscore => {
                ctx.fill_path(&rounded_rect_path(
                    cx,
                    cur_y + cursor.underline_depth,
                    cursor_width,
                    f64::from(cursor.thickness),
                    radius,
                ));
            }
        }

        last_ext.width += extra_cursor_advance;
    }

    // Enforce minimum input width (horizontal mode).
    let min_w = f64::from(look.input_width);
    if last_ext.width < min_w {
        last_ext.width = min_w;
    }

    // ── Result list ──────────────────────────────────────────────────────────
    let num_results_cap = if look.num_results == 0 {
        frame.results.len()
    } else {
        look.num_results as usize
    };
    let horizontal = look.horizontal;
    let result_spacing = f64::from(look.result_spacing);
    let clip_right = f64::from(clip.x + clip.width);
    let clip_bottom = f64::from(clip.y + clip.height);

    let mut drawn = 0usize;
    while drawn < num_results_cap {
        if horizontal {
            cur_x += last_ext.width + result_spacing;
        } else {
            cur_y += last_ext.height + result_spacing;
        }

        if look.num_results == 0 {
            let overflows = if horizontal {
                cur_x > clip_right
            } else {
                cur_y > clip_bottom
            };
            if overflows {
                break;
            }
        }

        let result_index = drawn + frame.first_result;
        let Some(text) = frame.results.get(result_index) else {
            break;
        };

        let is_selected = drawn == frame.selection;
        let theme = if is_selected {
            &themes.selection
        } else if result_index % 2 == 1 {
            &themes.alternate_result
        } else {
            &themes.default_result
        };

        let highlight =
            if is_selected && look.selection_highlight_color.a > 0.0 && !frame.input.is_empty() {
                find_match_position(text, frame.input)
                    .map(|(s, e)| (s, e, look.selection_highlight_color))
            } else {
                None
            };

        let row_layout = parley.layout_text(text, theme.foreground_color, highlight);
        let row_ext = layout_extents(&row_layout, default_lh);

        if look.num_results == 0 {
            let overflows = if horizontal {
                cur_x + row_ext.width > clip_right
            } else {
                cur_y + row_ext.height > clip_bottom
            };
            if overflows {
                break;
            }
        }

        draw_themed_background(
            ctx,
            base_scale,
            cur_x,
            cur_y,
            row_ext.width,
            row_ext.height,
            theme,
            Some(clip),
        );
        draw_layout(
            ctx,
            resources,
            &row_layout,
            base_scale,
            cur_x,
            cur_y,
            hint,
            None,
        );

        last_ext = row_ext;
        drawn += 1;
    }

    tracing::debug!("parley_backend::update drew {} results", drawn);
    drawn
}
