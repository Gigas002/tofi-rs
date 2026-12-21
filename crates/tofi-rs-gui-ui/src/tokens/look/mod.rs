//! The launcher's look: fonts, colours, spacing, and a theme for each piece of text.

use crate::tokens::color::Color;

/// Cursor drawing style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorStyle {
    /// Thin vertical bar (default).
    #[default]
    Bar,
    /// Full character-width filled block.
    Block,
    /// Horizontal underline.
    Underscore,
}

/// Per-side insets in logical pixels.
///
/// Negative values in [`TextTheme::padding`] are treated as "fill to edge"
/// by the launcher's painting.
#[derive(Debug, Clone, Copy, Default)]
pub struct Directional {
    /// Above.
    pub top: i32,
    /// To the right.
    pub right: i32,
    /// Below.
    pub bottom: i32,
    /// To the left.
    pub left: i32,
}

/// Text element theme — `None` fields inherit from the global defaults.
///
/// Call `TextTheme::resolve` with the fallback to obtain a
/// `ResolvedTextTheme` before drawing.
#[derive(Debug, Clone, Default)]
pub struct TextTheme {
    /// `None` → use entry foreground color.
    pub foreground_color: Option<Color>,
    /// `None` → transparent (α = 0), matching the C default.
    pub background_color: Option<Color>,
    /// `None` → all-zero padding.
    pub padding: Option<Directional>,
    /// `None` → 0 radius (square corners).
    pub background_corner_radius: Option<u32>,
}

/// Text theme with every field populated (after fallback resolution).
#[derive(Debug, Clone, Copy)]
pub struct ResolvedTextTheme {
    /// Text colour.
    pub foreground_color: Color,
    /// Background fill behind the text (alpha 0 = none).
    pub background_color: Color,
    /// Padding around the text background; negative sides fill to the clip edge.
    pub padding: Directional,
    /// Corner radius of the text background rectangle.
    pub background_corner_radius: u32,
}

impl TextTheme {
    /// Resolve `self` against `fallback`, filling in any `None` fields.
    pub fn resolve(&self, fallback: &ResolvedTextTheme) -> ResolvedTextTheme {
        ResolvedTextTheme {
            foreground_color: self.foreground_color.unwrap_or(fallback.foreground_color),
            background_color: self.background_color.unwrap_or(fallback.background_color),
            padding: self.padding.unwrap_or(fallback.padding),
            background_corner_radius: self
                .background_corner_radius
                .unwrap_or(fallback.background_corner_radius),
        }
    }
}

/// Every per-element text theme of a [`Look`], resolved against the global defaults.
#[derive(Debug, Clone, Copy)]
pub struct ResolvedThemes {
    /// Resolved prompt text theme.
    pub prompt: ResolvedTextTheme,
    /// Resolved input text theme.
    pub input: ResolvedTextTheme,
    /// Resolved placeholder text theme.
    pub placeholder: ResolvedTextTheme,
    /// Resolved default result row theme.
    pub default_result: ResolvedTextTheme,
    /// Resolved odd-row result theme (inherits from `default_result`).
    pub alternate_result: ResolvedTextTheme,
    /// Resolved selected result theme.
    pub selection: ResolvedTextTheme,
}

impl ResolvedThemes {
    /// Resolve all per-element text themes of `look` against its global foreground colour.
    pub fn from_look(look: &Look) -> Self {
        let transparent = Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        };
        let default_fallback = ResolvedTextTheme {
            foreground_color: look.foreground_color,
            background_color: transparent,
            padding: Directional::default(),
            background_corner_radius: 0,
        };
        let default_result = look.default_result_theme.resolve(&default_fallback);
        Self {
            prompt: look.prompt_theme.resolve(&default_fallback),
            input: look.input_theme.resolve(&default_fallback),
            placeholder: look.placeholder_theme.resolve(&default_fallback),
            default_result,
            alternate_result: look.alternate_result_theme.resolve(&default_result),
            selection: look.selection_theme.resolve(&default_fallback),
        }
    }
}

/// Cursor theme before backend metrics are applied.
///
/// `None` fields are resolved when the launcher is created.
#[derive(Debug, Clone)]
pub struct CursorTheme {
    /// Cursor color; `None` → use input foreground color.
    pub color: Option<Color>,
    /// Text color under a block cursor; `None` → use entry background color.
    pub text_color: Option<Color>,
    /// Bar, block or underscore.
    pub style: CursorStyle,
    /// The corner radius of a block cursor.
    pub corner_radius: u32,
    /// Bar / underscore thickness in pixels; `None` → font-computed default.
    pub thickness: Option<u32>,
    /// Show the cursor.
    pub show: bool,
}

impl Default for CursorTheme {
    fn default() -> Self {
        Self {
            color: None,
            text_color: None,
            style: CursorStyle::Bar,
            corner_radius: 0,
            thickness: None,
            show: true,
        }
    }
}

/// Cursor theme with all fields resolved using font metrics from a renderer backend.
#[derive(Debug, Clone, Copy)]
pub struct ResolvedCursorTheme {
    /// Cursor fill colour.
    pub color: Color,
    /// Text colour inside a block cursor.
    pub text_color: Color,
    /// Bar, block, or underscore.
    pub style: CursorStyle,
    /// Corner radius of the cursor rectangle.
    pub corner_radius: u32,
    /// Bar / underscore thickness in logical pixels.
    pub thickness: u32,
    /// Distance from the line top to the underline top in logical pixels.
    pub underline_depth: f64,
    /// Width of a typical character (`m`), used for block/underscore cursor width at end of input.
    pub em_width: f64,
    /// Whether the cursor is drawn.
    pub show: bool,
}

// ── Look ───────────────────────────────────────────────────────────────

/// How the launcher looks; fixed when it is created.
#[derive(Debug, Clone)]
pub struct Look {
    // Font
    /// The font family, or a path to a font file.
    pub font_name: String,
    /// The font size in points.
    pub font_size: u32,
    /// OpenType features, comma-separated (`"liga 0, smcp"`).
    pub font_features: String,
    /// Variable-font axes, comma-separated (`"wght 700"`).
    pub font_variations: String,
    /// Hint glyph outlines (fontconfig decides how); `false` turns hinting off.
    pub hint_font: bool,

    // Colors
    /// The text colour.
    pub foreground_color: Color,
    /// The window's background.
    pub background_color: Color,
    /// The matched part of the selected result.
    pub selection_highlight_color: Color,
    /// The border's colour.
    pub border_color: Color,
    /// The outline's colour, around the border.
    pub outline_color: Color,

    // Border / geometry
    /// The window's corner radius.
    pub corner_radius: u32,
    /// The border's width.
    pub border_width: u32,
    /// The outline's width.
    pub outline_width: u32,
    /// Space above the text.
    pub padding_top: u32,
    /// Space below the text.
    pub padding_bottom: u32,
    /// Space left of the text.
    pub padding_left: u32,
    /// Space right of the text.
    pub padding_right: u32,
    /// Whether text is cut at the padding instead of the border.
    pub clip_to_padding: bool,

    // Text layout
    /// The prompt before the input.
    pub prompt_text: String,
    /// Space between the prompt and the input.
    pub prompt_padding: u32,
    /// Shown while the input is empty.
    pub placeholder_text: String,
    /// How many results to show at most; 0 for as many as fit.
    pub num_results: u32,
    /// Space between results.
    pub result_spacing: i32,
    /// Results in a row after the input instead of a column under it.
    pub horizontal: bool,
    /// Minimum input field width in horizontal mode.
    pub input_width: u32,

    // Per-element themes
    /// The cursor.
    pub cursor_theme: CursorTheme,
    /// The prompt's text.
    pub prompt_theme: TextTheme,
    /// The input's text.
    pub input_theme: TextTheme,
    /// The placeholder's text.
    pub placeholder_theme: TextTheme,
    /// A result's text.
    pub default_result_theme: TextTheme,
    /// Every other result's text.
    pub alternate_result_theme: TextTheme,
    /// The selected result's text.
    pub selection_theme: TextTheme,

    // Input behaviour
    /// Whether the input shows as `hidden_character`s (passwords).
    pub hide_input: bool,
    /// UTF-8 string displayed per character when `hide_input` is `true`.
    /// Empty string = fully hidden.
    pub hidden_character: String,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            font_name: "Sans".into(),
            font_size: 24,
            font_features: String::new(),
            font_variations: String::new(),
            hint_font: true,
            foreground_color: Color {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 1.0,
            },
            background_color: Color {
                r: 0.106,
                g: 0.114,
                b: 0.118,
                a: 1.0,
            },
            selection_highlight_color: Color {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            },
            border_color: Color {
                r: 0.973,
                g: 0.149,
                b: 0.447,
                a: 1.0,
            },
            outline_color: Color {
                r: 0.031,
                g: 0.031,
                b: 0.0,
                a: 1.0,
            },
            corner_radius: 0,
            border_width: 12,
            outline_width: 4,
            padding_top: 8,
            padding_bottom: 8,
            padding_left: 8,
            padding_right: 8,
            clip_to_padding: true,
            prompt_text: "run: ".into(),
            prompt_padding: 0,
            placeholder_text: String::new(),
            num_results: 0,
            result_spacing: 0,
            horizontal: false,
            input_width: 0,
            cursor_theme: CursorTheme::default(),
            prompt_theme: TextTheme::default(),
            input_theme: TextTheme::default(),
            placeholder_theme: TextTheme::default(),
            default_result_theme: TextTheme::default(),
            alternate_result_theme: TextTheme::default(),
            selection_theme: TextTheme::default(),
            hide_input: false,
            hidden_character: "*".into(),
        }
    }
}

#[cfg(test)]
mod tests;
