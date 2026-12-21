//! Backend-neutral launcher frame contract, clip geometry, and match-highlight lookup.

use crate::tokens::look::Look;

#[cfg(test)]
mod tests;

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

/// Where text may be drawn, in logical pixels.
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

/// Exact logical-pixel clip rectangle and text origin computed from a [`Look`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipGeometry {
    /// Clip rectangle left edge in logical pixels.
    pub clip_x: f64,
    /// Clip rectangle top edge in logical pixels.
    pub clip_y: f64,
    /// Clip rectangle width in logical pixels (clamped to `>= 0.0`).
    pub clip_width: f64,
    /// Clip rectangle height in logical pixels (clamped to `>= 0.0`).
    pub clip_height: f64,
    /// Text drawing origin X in logical pixels.
    pub text_x: f64,
    /// Text drawing origin Y in logical pixels.
    pub text_y: f64,
}

impl ClipGeometry {
    /// Integer [`Clip`] rectangle matching the rounded/truncated logical clip coordinates.
    pub fn clip(&self) -> Clip {
        Clip {
            x: self.clip_x.max(0.0) as u32,
            y: self.clip_y.max(0.0) as u32,
            width: self.clip_width.max(0.0) as u32,
            height: self.clip_height.max(0.0) as u32,
        }
    }
}

/// Compute the clip rectangle (border + outline + optional padding + rounded-corner inset)
/// and the text origin for a window of `logical_width × logical_height` logical pixels.
pub fn clip_geometry(cfg: &Look, logical_width: u32, logical_height: u32) -> ClipGeometry {
    let bw = cfg.border_width as f64;
    let ow = cfg.outline_width as f64;
    let dx = 2.0 * ow + bw;

    let mut ox = dx;
    let mut oy = dx;
    let mut w = logical_width as f64 - 2.0 * dx;
    let mut h = logical_height as f64 - 2.0 * dx;

    if cfg.clip_to_padding {
        ox += cfg.padding_left as f64;
        oy += cfg.padding_top as f64;
        w -= (cfg.padding_left + cfg.padding_right) as f64;
        h -= (cfg.padding_top + cfg.padding_bottom) as f64;
    }

    let inner_r = (cfg.corner_radius as f64 - dx).max(0.0);
    let corner_dx = (inner_r * (1.0 - 1.0 / std::f64::consts::SQRT_2)).ceil();
    ox += corner_dx;
    oy += corner_dx;
    w -= 2.0 * corner_dx;
    h -= 2.0 * corner_dx;

    let (text_x, text_y) = if cfg.clip_to_padding {
        (ox, oy)
    } else {
        (ox + cfg.padding_left as f64, oy + cfg.padding_top as f64)
    };

    ClipGeometry {
        clip_x: ox,
        clip_y: oy,
        clip_width: w.max(0.0),
        clip_height: h.max(0.0),
        text_x,
        text_y,
    }
}

/// Case-insensitive substring search returning valid UTF-8 byte offsets in `haystack`.
///
/// Returns `Some((start_byte, end_byte))` when `needle` is found in `haystack` and maps
/// cleanly onto character boundaries of `haystack`.
pub fn find_match_position(haystack: &str, needle: &str) -> Option<(usize, usize)> {
    if needle.is_empty() {
        return None;
    }
    let hay_lower = haystack.to_lowercase();
    let need_lower = needle.to_lowercase();
    let pos = hay_lower.find(&need_lower)?;
    let end = pos + needle.len();
    if end <= haystack.len() && haystack.is_char_boundary(pos) && haystack.is_char_boundary(end) {
        return Some((pos, end));
    }
    // Fallback when case folding changes byte lengths (e.g. 'İ' → "i\u{307}"):
    // map matched lowercase character counts back to original haystack char boundaries.
    let start_chars = hay_lower[..pos].chars().count();
    let match_chars = needle.chars().count();
    let mut indices = haystack.char_indices().map(|(i, _)| i);
    let start_byte = indices.nth(start_chars)?;
    let end_byte = if match_chars == 0 {
        start_byte
    } else {
        haystack[start_byte..]
            .char_indices()
            .nth(match_chars)
            .map(|(off, _)| start_byte + off)
            .unwrap_or(haystack.len())
    };
    Some((start_byte, end_byte))
}
