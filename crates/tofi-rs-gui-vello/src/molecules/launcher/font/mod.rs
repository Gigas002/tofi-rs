//! Parsing `Look` font settings (Pango-style font names, optional font file paths,
//! OpenType features, and variable-font axes) into Parley style values.

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use parley::fontique::Blob;
use parley::setting::Tag;
use parley::style::{FontFamilyName, FontStyle, FontWeight, FontWidth, GenericFamily};
use parley::{FontContext, FontFamily, FontFeature, FontVariation};

#[cfg(test)]
mod tests;

/// Parsed font configuration ready to apply to every Parley layout builder.
#[derive(Debug, Clone)]
pub(crate) struct FontSpec {
    /// Ordered family list (primary family + fallback generic family).
    pub families: Vec<FontFamilyName<'static>>,
    /// Font size in logical pixels (96 DPI: `pt * 4 / 3`).
    pub font_size_px: f32,
    /// Font weight (default Normal).
    pub weight: FontWeight,
    /// Font style (Normal / Italic / Oblique).
    pub style: FontStyle,
    /// Font width / stretch (default Normal).
    pub width: FontWidth,
    /// Parsed OpenType font features.
    pub features: Vec<FontFeature>,
    /// Parsed variable-font axis settings.
    pub variations: Vec<FontVariation>,
}

impl FontSpec {
    /// Build a [`FontSpec`] from `Look`'s font fields, registering a custom font file if
    /// `font_name` points to an existing file on disk.
    pub(crate) fn from_look(
        font_cx: &mut FontContext,
        font_name: &str,
        font_size_pt: u32,
        font_features: &str,
        font_variations: &str,
    ) -> Self {
        let font_size_px = (font_size_pt as f32) * (96.0 / 72.0);
        let features = parse_features(font_features);
        let variations = parse_variations(font_variations);

        // If `font_name` is a path to an existing font file, register it into fontique.
        let path = Path::new(font_name);
        if path.is_file()
            && let Ok(bytes) = std::fs::read(path)
        {
            let registered = font_cx
                .collection
                .register_fonts(Blob::new(Arc::new(bytes)), None);
            if let Some((family_id, _)) = registered.first()
                && let Some(name) = font_cx.collection.family_name(*family_id)
            {
                return Self {
                    families: vec![
                        FontFamilyName::Named(Cow::Owned(name.to_owned())),
                        FontFamilyName::Generic(GenericFamily::SansSerif),
                    ],
                    font_size_px,
                    weight: FontWeight::NORMAL,
                    style: FontStyle::Normal,
                    width: FontWidth::NORMAL,
                    features,
                    variations,
                };
            }
        }

        let (families, weight, style, width) = parse_font_description(font_name);
        Self {
            families,
            font_size_px,
            weight,
            style,
            width,
            features,
            variations,
        }
    }

    /// Borrow the font family list as a Parley [`FontFamily`].
    pub(crate) fn family(&self) -> FontFamily<'_> {
        FontFamily::List(Cow::Borrowed(&self.families))
    }
}

/// Parse a Pango-style font description (`"DejaVu Sans Bold Italic"`, `"Monospace"`,
/// `"Inter SemiBold"`) into a family stack plus weight, style, and width.
pub(crate) fn parse_font_description(
    desc: &str,
) -> (
    Vec<FontFamilyName<'static>>,
    FontWeight,
    FontStyle,
    FontWidth,
) {
    let mut tokens: Vec<&str> = desc.split_whitespace().collect();
    let mut weight = FontWeight::NORMAL;
    let mut style = FontStyle::Normal;
    let mut width = FontWidth::NORMAL;

    // Strip trailing Pango size/style/weight/width keywords while keeping at least one token
    // for the family name.
    while tokens.len() > 1 {
        let last = tokens[tokens.len() - 1];
        // Ignore a trailing numeric point size (Look::font_size always takes precedence).
        if last.parse::<f32>().is_ok() {
            tokens.pop();
            continue;
        }
        let lower = last.to_ascii_lowercase();
        let matched = match lower.as_str() {
            "thin" => {
                weight = FontWeight::THIN;
                true
            }
            "ultralight" | "extralight" => {
                weight = FontWeight::EXTRA_LIGHT;
                true
            }
            "light" => {
                weight = FontWeight::LIGHT;
                true
            }
            "regular" | "normal" | "book" => {
                weight = FontWeight::NORMAL;
                true
            }
            "medium" => {
                weight = FontWeight::MEDIUM;
                true
            }
            "semibold" | "demibold" => {
                weight = FontWeight::SEMI_BOLD;
                true
            }
            "bold" => {
                weight = FontWeight::BOLD;
                true
            }
            "ultrabold" | "extrabold" => {
                weight = FontWeight::EXTRA_BOLD;
                true
            }
            "heavy" | "black" => {
                weight = FontWeight::BLACK;
                true
            }
            "italic" => {
                style = FontStyle::Italic;
                true
            }
            "oblique" => {
                style = FontStyle::Oblique(None);
                true
            }
            "ultracondensed" | "extracondensed" => {
                width = FontWidth::EXTRA_CONDENSED;
                true
            }
            "condensed" => {
                width = FontWidth::CONDENSED;
                true
            }
            "semicondensed" => {
                width = FontWidth::SEMI_CONDENSED;
                true
            }
            "semiexpanded" => {
                width = FontWidth::SEMI_EXPANDED;
                true
            }
            "expanded" => {
                width = FontWidth::EXPANDED;
                true
            }
            "ultraexpanded" | "extraexpanded" => {
                width = FontWidth::EXTRA_EXPANDED;
                true
            }
            _ => false,
        };
        if matched {
            tokens.pop();
        } else {
            break;
        }
    }

    let family_str = tokens.join(" ");
    let family_str = family_str.trim().trim_end_matches(',');

    let mut families = Vec::with_capacity(2);
    if !family_str.is_empty() {
        let lower = family_str.to_ascii_lowercase();
        let generic = match lower.as_str() {
            "sans" | "sans-serif" => Some(GenericFamily::SansSerif),
            "serif" => Some(GenericFamily::Serif),
            "monospace" | "mono" => Some(GenericFamily::Monospace),
            "cursive" => Some(GenericFamily::Cursive),
            "fantasy" => Some(GenericFamily::Fantasy),
            "system-ui" => Some(GenericFamily::SystemUi),
            _ => None,
        };
        match generic {
            Some(g) => families.push(FontFamilyName::Generic(g)),
            None => families.push(FontFamilyName::Named(Cow::Owned(family_str.to_owned()))),
        }
    }
    if !families.contains(&FontFamilyName::Generic(GenericFamily::SansSerif)) {
        families.push(FontFamilyName::Generic(GenericFamily::SansSerif));
    }

    (families, weight, style, width)
}

/// Parse comma-separated OpenType features in Pango or CSS syntax:
/// `"liga 0, smcp"`, `"+kern, -liga"`, `"ss01=1"`, `"\"liga\" 0, \"smcp\" on"`.
pub(crate) fn parse_features(input: &str) -> Vec<FontFeature> {
    let mut out = Vec::new();
    for raw in input.split(',') {
        let item = raw.trim();
        if item.is_empty() {
            continue;
        }
        // Prefix `+tag` / `-tag` syntax.
        if let Some(rest) = item.strip_prefix('+') {
            if let Some(tag) = parse_tag(rest) {
                out.push(FontFeature::new(tag, 1));
            }
            continue;
        }
        if let Some(rest) = item.strip_prefix('-') {
            if let Some(tag) = parse_tag(rest) {
                out.push(FontFeature::new(tag, 0));
            }
            continue;
        }

        // `tag=val`, `tag val`, or bare `tag` (meaning 1).
        let (tag_str, val_str) = if let Some((t, v)) = item.split_once('=') {
            (t.trim(), Some(v.trim()))
        } else if let Some((t, v)) = item.split_once(char::is_whitespace) {
            (t.trim(), Some(v.trim()))
        } else {
            (item, None)
        };

        let Some(tag) = parse_tag(tag_str) else {
            continue;
        };
        let value = match val_str {
            None | Some("") | Some("on") | Some("ON") => 1,
            Some("off") | Some("OFF") => 0,
            Some(v) => match v.parse::<u16>() {
                Ok(n) => n,
                Err(_) => continue,
            },
        };
        out.push(FontFeature::new(tag, value));
    }
    out
}

/// Parse comma-separated variable-font axis settings in Pango or CSS syntax:
/// `"wght 700, wdth 90"`, `"wght=700"`, `"\"wght\" 700"`.
pub(crate) fn parse_variations(input: &str) -> Vec<FontVariation> {
    let mut out = Vec::new();
    for raw in input.split(',') {
        let item = raw.trim();
        if item.is_empty() {
            continue;
        }
        let Some((tag_str, val_str)) = item
            .split_once('=')
            .or_else(|| item.split_once(char::is_whitespace))
        else {
            continue;
        };
        let Some(tag) = parse_tag(tag_str.trim()) else {
            continue;
        };
        let Ok(value) = val_str.trim().parse::<f32>() else {
            continue;
        };
        if value.is_finite() {
            out.push(FontVariation::new(tag, value));
        }
    }
    out
}

/// Strip optional single/double quotes and parse a 4-byte OpenType [`Tag`].
fn parse_tag(raw: &str) -> Option<Tag> {
    let unquoted = raw.trim().trim_matches('"').trim_matches('\'');
    Tag::parse(unquoted)
}
