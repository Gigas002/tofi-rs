//! From the settings to the window and the look: which output, how big, where, and the
//! design system's [`Look`](tofi_rs_gui_ui::tokens::look::Look).

use crate::settings::Settings;

#[cfg(test)]
mod tests;

pub(crate) fn select_output<'a>(
    outputs: &'a [tofi_rs_wayland::OutputInfo],
    target: &str,
) -> Option<&'a tofi_rs_wayland::OutputInfo> {
    if target.is_empty() {
        return outputs.first();
    }
    match outputs.iter().find(|o| o.name == target) {
        found @ Some(_) => found,
        None => {
            tracing::warn!(
                target = %target,
                "requested output not found; letting compositor choose",
            );
            None
        }
    }
}

/// The logical size of `output`, which percentages and margins refer to.
pub(crate) fn output_size(output: Option<&tofi_rs_wayland::OutputInfo>) -> (u32, u32) {
    output
        .map(tofi_rs_wayland::OutputInfo::logical_size)
        .filter(|&(w, h)| w > 0 && h > 0)
        .unwrap_or((1920, 1080))
}

pub(crate) fn px(uv: &crate::theme::UnitValue, dim: u32) -> u32 {
    if uv.is_percent {
        uv.value * dim / 100
    } else {
        uv.value
    }
}

/// Physical pixels per logical pixel that the theme's pixel values must be
/// divided by to become logical: the output's scale with `scale = false`
/// (values are physical pixels), else 1.
pub(crate) fn pixel_scale(
    settings: &Settings,
    output: Option<&tofi_rs_wayland::OutputInfo>,
) -> f64 {
    if settings.scale {
        return 1.0;
    }
    output
        .map(|o| (o.physical_size(), o.logical_size()))
        .filter(|&(_, (lw, _))| lw > 0)
        .map(|((pw, _), (lw, _))| pw as f64 / lw as f64)
        .unwrap_or(1.0)
}

/// Like [`px`], but a pixel value is divided by `px_scale` (see [`pixel_scale`]);
/// a percentage of a logical `dim` is already logical.
pub(crate) fn logical_px(uv: &crate::theme::UnitValue, dim: u32, px_scale: f64) -> u32 {
    if uv.is_percent {
        px(uv, dim)
    } else {
        (uv.value as f64 / px_scale).round() as u32
    }
}

pub(crate) fn make_surface_config(
    settings: &Settings,
    out_w: u32,
    out_h: u32,
    px_scale: f64,
    output: Option<tofi_rs_wayland::OutputInfo>,
) -> tofi_rs_wayland::surface::SurfaceConfig {
    let l = |uv, dim| logical_px(uv, dim, px_scale);
    tofi_rs_wayland::surface::SurfaceConfig {
        width: l(&settings.width, out_w),
        height: l(&settings.height, out_h),
        anchor: anchor_to_layer(settings.anchor),
        exclusive_zone: -1,
        margin_top: l(&settings.margin_top, out_h) as i32,
        margin_right: l(&settings.margin_right, out_w) as i32,
        margin_bottom: l(&settings.margin_bottom, out_h) as i32,
        margin_left: l(&settings.margin_left, out_w) as i32,
        output,
    }
}

pub(crate) fn make_entry_config(
    settings: &Settings,
    width: u32,
    height: u32,
) -> tofi_rs_gui_ui::tokens::look::Look {
    tofi_rs_gui_ui::tokens::look::Look {
        font_name: settings.font.clone(),
        font_size: settings.font_size,
        font_features: settings.font_features.clone(),
        font_variations: settings.font_variations.clone(),
        hint_font: settings.hint_font,
        foreground_color: settings.foreground_color,
        background_color: settings.background_color,
        border_color: settings.border_color,
        outline_color: settings.outline_color,
        selection_highlight_color: settings.selection_highlight_color,
        corner_radius: settings.corner_radius,
        border_width: settings.border_width,
        outline_width: settings.outline_width,
        padding_top: px(&settings.padding_top, height),
        padding_bottom: px(&settings.padding_bottom, height),
        padding_left: px(&settings.padding_left, width),
        padding_right: px(&settings.padding_right, width),
        clip_to_padding: settings.clip_to_padding,
        prompt_text: settings.prompt_text.clone(),
        prompt_padding: settings.prompt_padding,
        placeholder_text: String::new(),
        num_results: settings.num_results,
        result_spacing: settings.result_spacing as i32,
        horizontal: settings.horizontal,
        input_width: 0,
        hide_input: settings.hide_input,
        hidden_character: settings.hidden_character.to_string(),
        prompt_theme: text_style_to_entry(&settings.prompt_style),
        input_theme: text_style_to_entry(&settings.input_style),
        placeholder_theme: text_style_to_entry(&crate::theme::TextStyle::default()),
        default_result_theme: text_style_to_entry(&settings.default_result_style),
        alternate_result_theme: text_style_to_entry(&settings.alternate_result_style),
        selection_theme: text_style_to_entry(&settings.selection_style),
        cursor_theme: cursor_to_entry(&settings.cursor),
    }
}

pub(crate) fn text_style_to_entry(
    t: &crate::theme::TextStyle,
) -> tofi_rs_gui_ui::tokens::look::TextTheme {
    tofi_rs_gui_ui::tokens::look::TextTheme {
        foreground_color: t.foreground_color,
        background_color: t.background_color,
        padding: t
            .padding
            .map(|p| tofi_rs_gui_ui::tokens::look::Directional {
                top: p.top as i32,
                right: p.right as i32,
                bottom: p.bottom as i32,
                left: p.left as i32,
            }),
        background_corner_radius: t.background_corner_radius,
    }
}

pub(crate) fn cursor_to_entry(
    c: &crate::theme::Cursor,
) -> tofi_rs_gui_ui::tokens::look::CursorTheme {
    use crate::theme::CursorKind;
    use tofi_rs_gui_ui::tokens::look::CursorStyle;
    tofi_rs_gui_ui::tokens::look::CursorTheme {
        color: c.color,
        text_color: c.text_color,
        style: match c.kind {
            CursorKind::Bar => CursorStyle::Bar,
            CursorKind::Block => CursorStyle::Block,
            CursorKind::Underscore => CursorStyle::Underscore,
        },
        corner_radius: c.corner_radius,
        thickness: c.thickness,
        show: c.show,
    }
}

pub(crate) fn anchor_to_layer(anchor: crate::theme::Anchor) -> tofi_rs_wayland::Anchor {
    use crate::theme::Anchor as A;
    use tofi_rs_wayland::Anchor;
    match anchor {
        A::TopLeft => Anchor::Top | Anchor::Left,
        A::Top => Anchor::Top | Anchor::Left | Anchor::Right,
        A::TopRight => Anchor::Top | Anchor::Right,
        A::Right => Anchor::Right | Anchor::Top | Anchor::Bottom,
        A::BottomRight => Anchor::Bottom | Anchor::Right,
        A::Bottom => Anchor::Bottom | Anchor::Left | Anchor::Right,
        A::BottomLeft => Anchor::Bottom | Anchor::Left,
        A::Left => Anchor::Left | Anchor::Top | Anchor::Bottom,
        A::Center => Anchor::empty(),
    }
}
